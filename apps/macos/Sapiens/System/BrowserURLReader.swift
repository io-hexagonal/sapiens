// SPDX-License-Identifier: AGPL-3.0-only
import AppKit

final class BrowserURLReader {
    private static let safari = "com.apple.Safari"
    private static let chromium: Set<String> = [
        "com.google.Chrome", "com.microsoft.edgemac", "com.brave.Browser",
        "company.thebrowser.Browser", "com.vivaldi.Vivaldi", "com.operasoftware.Opera",
    ]
    private static let accessibilityOnly: Set<String> = ["org.mozilla.firefox"]

    private var windowLastAskedOverAppleScript = ""
    private var urlLastAnsweredOverAppleScript: String?

    func currentURL(bundleID: String, window: AXUIElement?, windowTitle: String) -> String? {
        let scriptable = bundleID == Self.safari || Self.chromium.contains(bundleID)
        guard scriptable || Self.accessibilityOnly.contains(bundleID) else { return nil }

        if let url = urlFromAccessibility(window) { return url }
        guard scriptable else { return nil }
        return urlFromAppleScriptAskedOncePerWindowTitle(bundleID: bundleID, windowTitle: windowTitle)
    }

    private func urlFromAccessibility(_ window: AXUIElement?) -> String? {
        guard let window, let url = WindowInspector.string(window, attribute: "AXDocument"), url.hasPrefix("http") else { return nil }
        return url
    }

    private func urlFromAppleScriptAskedOncePerWindowTitle(bundleID: String, windowTitle: String) -> String? {
        let window = bundleID + "|" + windowTitle
        if window == windowLastAskedOverAppleScript { return urlLastAnsweredOverAppleScript }
        windowLastAskedOverAppleScript = window
        urlLastAnsweredOverAppleScript = urlFromAppleScript(bundleID: bundleID)
        return urlLastAnsweredOverAppleScript
    }

    private func urlFromAppleScript(bundleID: String) -> String? {
        let source = bundleID == Self.safari
            ? "tell application id \"\(bundleID)\" to return URL of front document"
            : "tell application id \"\(bundleID)\" to return URL of active tab of front window"
        var error: NSDictionary?
        let result = NSAppleScript(source: source)?.executeAndReturnError(&error)
        return result?.stringValue
    }
}
