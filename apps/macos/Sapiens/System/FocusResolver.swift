// SPDX-License-Identifier: AGPL-3.0-only
import AppKit

final class FocusResolver {
    enum Source: String {
        case frontmost = "Frontmost app"
        case click = "Mouse click on its window"
        case keyboardFocus = "Keyboard focus"
    }

    struct Target {
        let pid: pid_t
        let name: String
        let identity: String
        let windowTitle: String
        let window: AXUIElement?
        let source: Source
    }

    private struct Signal {
        var pid: pid_t
        var source: Source
        var windowID: CGWindowID?
        var ownerName: String?
    }

    private var mostRecentSignal: Signal?
    private var lastFrontmostPID: pid_t?
    private var lastKeyboardPID: pid_t?
    private var monitorOfClicksOutsideThisApp: Any?

    private(set) var summary = "—"

    func start() {
        mostRecentSignal = nil
        lastFrontmostPID = nil
        lastKeyboardPID = nil
        monitorOfClicksOutsideThisApp = NSEvent.addGlobalMonitorForEvents(matching: [.leftMouseDown, .rightMouseDown, .otherMouseDown]) { [weak self] event in
            self?.clicked(event)
        }
    }

    func stop() {
        if let monitorOfClicksOutsideThisApp { NSEvent.removeMonitor(monitorOfClicksOutsideThisApp) }
        monitorOfClicksOutsideThisApp = nil
        summary = "—"
    }

    func resolve() -> Target? {
        let frontmost = NSWorkspace.shared.frontmostApplication
        noteIfFrontmostChanged(to: frontmost)
        let keyboardPID = Self.keyboardFocusPID()
        noteIfKeyboardFocusMoved(to: keyboardPID)

        var windows: [WindowList.Window] = []
        if let signal = mostRecentSignal {
            let isStillTrue: Bool
            switch signal.source {
            case .frontmost: isStillTrue = frontmost?.processIdentifier == signal.pid
            case .keyboardFocus: isStillTrue = keyboardPID == signal.pid
            case .click:
                windows = WindowList.onScreen()
                let clickedWindowIsStillOnScreen = windows.contains { $0.id == signal.windowID }
                isStillTrue = clickedWindowIsStillOnScreen
            }
            if !isStillTrue { mostRecentSignal = nil }
        }

        guard let pid = mostRecentSignal?.pid ?? frontmost?.processIdentifier else {
            summary = "No app identified"
            return nil
        }
        let app = NSRunningApplication(processIdentifier: pid)
        let source: Source = pid == frontmost?.processIdentifier ? .frontmost : (mostRecentSignal?.source ?? .frontmost)

        let name = app?.localizedName ?? mostRecentSignal?.ownerName ?? "Process \(pid)"
        let standInForAnAppWithoutBundleID = app?.executableURL?.path ?? "process:\(name)"
        let identity = app?.bundleIdentifier ?? standInForAnAppWithoutBundleID

        let window = WindowInspector.focusedWindow(pid: pid)
        var title = window.flatMap { WindowInspector.string($0, attribute: "AXTitle") } ?? ""
        if title.isEmpty { title = titleFromWindowList(pid: pid, windows: &windows) }

        if source == .frontmost {
            summary = source.rawValue
        } else {
            summary = "\(source.rawValue) (macOS reports \(frontmost?.localizedName ?? "nothing") as frontmost)"
        }
        return Target(pid: pid, name: name, identity: identity, windowTitle: title, window: window, source: source)
    }

    private func noteIfFrontmostChanged(to frontmost: NSRunningApplication?) {
        guard frontmost?.processIdentifier != lastFrontmostPID else { return }
        lastFrontmostPID = frontmost?.processIdentifier
        if let frontmost { mostRecentSignal = Signal(pid: frontmost.processIdentifier, source: .frontmost) }
    }

    private func noteIfKeyboardFocusMoved(to keyboardPID: pid_t?) {
        guard keyboardPID != lastKeyboardPID else { return }
        lastKeyboardPID = keyboardPID
        if let keyboardPID { mostRecentSignal = Signal(pid: keyboardPID, source: .keyboardFocus) }
    }

    private func titleFromWindowList(pid: pid_t, windows: inout [WindowList.Window]) -> String {
        if windows.isEmpty { windows = WindowList.onScreen() }
        let clickedWindow = windows.first { $0.id == mostRecentSignal?.windowID && $0.pid == pid }
        let frontmostTitledNormalWindow = windows.first { $0.pid == pid && $0.isNormalLevel && !($0.title ?? "").isEmpty }
        return clickedWindow?.title ?? frontmostTitledNormalWindow?.title ?? ""
    }

    private func clicked(_ event: NSEvent) {
        let windows = WindowList.onScreen()
        let windowTheSystemSaysTookTheClick = UInt32(exactly: event.windowNumber).flatMap { number in
            number == 0 ? nil : windows.first { $0.id == number }
        }
        let pointer = CGEvent(source: nil)?.location
        let hit = windowTheSystemSaysTookTheClick ?? pointer.flatMap { point in
            Self.topmostVisibleWindow(at: point, in: windows)
        }
        guard let hit, !hit.isMenuBarOrDock else { return }
        mostRecentSignal = Signal(pid: hit.pid, source: .click, windowID: hit.id, ownerName: hit.ownerName)
    }

    private static func topmostVisibleWindow(at point: CGPoint, in windowsFrontToBack: [WindowList.Window]) -> WindowList.Window? {
        windowsFrontToBack.first { $0.bounds.contains(point) && $0.alpha > 0 && !$0.isMenuBarOrDock }
    }

    private static func keyboardFocusPID() -> pid_t? {
        guard AXIsProcessTrusted() else { return nil }
        let system = AXUIElementCreateSystemWide()
        AXUIElementSetMessagingTimeout(system, WindowInspector.secondsToWaitForAHungApp)
        var value: CFTypeRef?
        guard AXUIElementCopyAttributeValue(system, "AXFocusedUIElement" as CFString, &value) == .success,
              let value, CFGetTypeID(value) == AXUIElementGetTypeID() else { return nil }
        var pid: pid_t = 0
        guard AXUIElementGetPid(value as! AXUIElement, &pid) == .success, pid > 0 else { return nil }
        return pid
    }
}
