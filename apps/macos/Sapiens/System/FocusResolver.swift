// SPDX-License-Identifier: AGPL-3.0-only
import AppKit

final class FocusResolver {
    private enum Source {
        case frontmost, click, keyboardFocus
    }

    private struct Signal {
        var pid: pid_t
        var source: Source
        var windowID: CGWindowID?
    }

    private static let secondsToWaitForAHungApp: Float = 0.25

    private var mostRecentSignal: Signal?
    private var lastFrontmostPID: pid_t?
    private var lastKeyboardPID: pid_t?
    private var monitorOfClicksOutsideThisApp: Any?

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
    }

    func resolve() -> pid_t? {
        let frontmost = NSWorkspace.shared.frontmostApplication
        noteIfFrontmostChanged(to: frontmost)
        let keyboardPID = Self.keyboardFocusPID()
        noteIfKeyboardFocusMoved(to: keyboardPID)

        if let signal = mostRecentSignal {
            let isStillTrue: Bool
            switch signal.source {
            case .frontmost: isStillTrue = frontmost?.processIdentifier == signal.pid
            case .keyboardFocus: isStillTrue = keyboardPID == signal.pid
            case .click:
                let clickedWindowIsStillOnScreen = WindowList.onScreenFrontToBack().contains { $0.id == signal.windowID }
                isStillTrue = clickedWindowIsStillOnScreen
            }
            if !isStillTrue { mostRecentSignal = nil }
        }

        return mostRecentSignal?.pid ?? frontmost?.processIdentifier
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

    private func clicked(_ event: NSEvent) {
        let windows = WindowList.onScreenFrontToBack()
        let windowTheSystemSaysTookTheClick = UInt32(exactly: event.windowNumber).flatMap { number in
            number == 0 ? nil : windows.first { $0.id == number }
        }
        let pointer = CGEvent(source: nil)?.location
        let hit = windowTheSystemSaysTookTheClick ?? pointer.flatMap { point in
            Self.topmostVisibleWindow(at: point, in: windows)
        }
        guard let hit, !hit.isMenuBarOrDock else { return }
        mostRecentSignal = Signal(pid: hit.pid, source: .click, windowID: hit.id)
    }

    private static func topmostVisibleWindow(at point: CGPoint, in windowsFrontToBack: [WindowList.Window]) -> WindowList.Window? {
        windowsFrontToBack.first { $0.bounds.contains(point) && $0.alpha > 0 && !$0.isMenuBarOrDock }
    }

    private static func keyboardFocusPID() -> pid_t? {
        guard AXIsProcessTrusted() else { return nil }
        let system = AXUIElementCreateSystemWide()
        AXUIElementSetMessagingTimeout(system, secondsToWaitForAHungApp)
        var value: CFTypeRef?
        guard AXUIElementCopyAttributeValue(system, "AXFocusedUIElement" as CFString, &value) == .success,
              let value, CFGetTypeID(value) == AXUIElementGetTypeID() else { return nil }
        var pid: pid_t = 0
        guard AXUIElementGetPid(value as! AXUIElement, &pid) == .success, pid > 0 else { return nil }
        return pid
    }
}
