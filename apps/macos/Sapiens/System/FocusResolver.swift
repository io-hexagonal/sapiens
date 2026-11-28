// SPDX-License-Identifier: AGPL-3.0-only
import AppKit

/// Works out which app the user is really interacting with.
///
/// Asking macOS for the "frontmost application" is not enough: menu bar apps, floating
/// panels, launchers and overlays can take clicks and typing without ever becoming
/// frontmost. So three signals are watched, and the most recent one wins:
///   1. the frontmost app changed,
///   2. a mouse click landed on a window (whoever owns that window),
///   3. keyboard focus moved to another process (needs Accessibility).
final class FocusResolver {
    enum Source: String {
        case frontmost = "Frontmost app"
        case click = "Mouse click on its window"
        case keyboardFocus = "Keyboard focus"
    }

    struct Target {
        let pid: pid_t
        let name: String
        /// Bundle identifier, or a stand-in for apps that have none, so two such apps never look alike.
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

    private var latest: Signal?
    private var lastFrontmostPID: pid_t?
    private var lastKeyboardPID: pid_t?
    private var clickMonitor: Any?

    /// One line describing the last decision, shown on the Live screen.
    private(set) var summary = "—"

    func start() {
        latest = nil
        lastFrontmostPID = nil
        lastKeyboardPID = nil
        // Mouse clicks anywhere outside this app. Needs no permission.
        clickMonitor = NSEvent.addGlobalMonitorForEvents(matching: [.leftMouseDown, .rightMouseDown, .otherMouseDown]) { [weak self] event in
            self?.clicked(event)
        }
    }

    func stop() {
        if let clickMonitor { NSEvent.removeMonitor(clickMonitor) }
        clickMonitor = nil
        summary = "—"
    }

    /// Called once a second. Returns nil when nothing can be identified.
    func resolve() -> Target? {
        let frontmost = NSWorkspace.shared.frontmostApplication
        if frontmost?.processIdentifier != lastFrontmostPID {
            lastFrontmostPID = frontmost?.processIdentifier
            if let frontmost { latest = Signal(pid: frontmost.processIdentifier, source: .frontmost) }
        }
        let keyboardPID = Self.keyboardFocusPID()
        if keyboardPID != lastKeyboardPID {
            lastKeyboardPID = keyboardPID
            if let keyboardPID { latest = Signal(pid: keyboardPID, source: .keyboardFocus) }
        }

        // Drop the signal once it stops being true.
        var windows: [WindowList.Window] = []
        if let signal = latest {
            let stillValid: Bool
            switch signal.source {
            case .frontmost: stillValid = frontmost?.processIdentifier == signal.pid
            case .keyboardFocus: stillValid = keyboardPID == signal.pid
            case .click:
                // A click counts for as long as the clicked window stays on screen.
                windows = WindowList.onScreen()
                stillValid = windows.contains { $0.id == signal.windowID }
            }
            if !stillValid { latest = nil }
        }

        guard let pid = latest?.pid ?? frontmost?.processIdentifier else {
            summary = "No app identified"
            return nil
        }
        let app = NSRunningApplication(processIdentifier: pid)
        let source: Source = pid == frontmost?.processIdentifier ? .frontmost : (latest?.source ?? .frontmost)

        let name = app?.localizedName ?? latest?.ownerName ?? "Process \(pid)"
        let identity = app?.bundleIdentifier ?? app?.executableURL?.path ?? "process:\(name)"

        // Window title: Accessibility first, then the window list (which needs Screen Recording for names).
        let window = WindowInspector.focusedWindow(pid: pid)
        var title = window.flatMap { WindowInspector.string($0, attribute: "AXTitle") } ?? ""
        if title.isEmpty {
            if windows.isEmpty { windows = WindowList.onScreen() }
            let clicked = windows.first { $0.id == latest?.windowID && $0.pid == pid }
            title = clicked?.title ?? windows.first { $0.pid == pid && $0.layer == 0 && !($0.title ?? "").isEmpty }?.title ?? ""
        }

        if source == .frontmost {
            summary = source.rawValue
        } else {
            summary = "\(source.rawValue) (macOS reports \(frontmost?.localizedName ?? "nothing") as frontmost)"
        }
        return Target(pid: pid, name: name, identity: identity, windowTitle: title, window: window, source: source)
    }

    private func clicked(_ event: NSEvent) {
        let windows = WindowList.onScreen()
        // Prefer the window the system says took the click; otherwise the topmost window under the pointer.
        let byNumber = UInt32(exactly: event.windowNumber).flatMap { number in
            number == 0 ? nil : windows.first { $0.id == number }
        }
        let location = CGEvent(source: nil)?.location
        let hit = byNumber ?? location.flatMap { point in
            windows.first { $0.bounds.contains(point) && $0.alpha > 0 && !$0.isSystemChrome }
        }
        guard let hit, !hit.isSystemChrome else { return }
        latest = Signal(pid: hit.pid, source: .click, windowID: hit.id, ownerName: hit.ownerName)
    }

    /// The process that currently receives typing. Nil without the Accessibility permission.
    private static func keyboardFocusPID() -> pid_t? {
        guard AXIsProcessTrusted() else { return nil }
        let system = AXUIElementCreateSystemWide()
        AXUIElementSetMessagingTimeout(system, 0.25)
        var value: CFTypeRef?
        guard AXUIElementCopyAttributeValue(system, "AXFocusedUIElement" as CFString, &value) == .success,
              let value, CFGetTypeID(value) == AXUIElementGetTypeID() else { return nil }
        var pid: pid_t = 0
        guard AXUIElementGetPid(value as! AXUIElement, &pid) == .success, pid > 0 else { return nil }
        return pid
    }
}
