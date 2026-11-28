// SPDX-License-Identifier: AGPL-3.0-only
import AppKit

/// Finds the URL of the page open in the frontmost browser window.
/// First tries the window's Accessibility "document" attribute (no extra permission),
/// then falls back to asking the browser over AppleScript (prompts for Automation once per browser).
final class BrowserURLReader {
    private static let safari = "com.apple.Safari"
    private static let chromium: Set<String> = [
        "com.google.Chrome", "com.microsoft.edgemac", "com.brave.Browser",
        "company.thebrowser.Browser", "com.vivaldi.Vivaldi", "com.operasoftware.Opera",
    ]
    private static let accessibilityOnly: Set<String> = ["org.mozilla.firefox"]

    // AppleScript is slow, so only ask again when the window title changes.
    private var cacheKey = ""
    private var cachedURL: String?

    func currentURL(bundleID: String, window: AXUIElement?, windowTitle: String) -> String? {
        let scriptable = bundleID == Self.safari || Self.chromium.contains(bundleID)
        guard scriptable || Self.accessibilityOnly.contains(bundleID) else { return nil }

        if let window, let url = WindowInspector.string(window, attribute: "AXDocument"), url.hasPrefix("http") {
            return url
        }
        guard scriptable else { return nil }

        let key = bundleID + "|" + windowTitle
        if key == cacheKey { return cachedURL }
        cacheKey = key
        cachedURL = viaAppleScript(bundleID: bundleID)
        return cachedURL
    }

    private func viaAppleScript(bundleID: String) -> String? {
        let source = bundleID == Self.safari
            ? "tell application id \"\(bundleID)\" to return URL of front document"
            : "tell application id \"\(bundleID)\" to return URL of active tab of front window"
        var error: NSDictionary?
        let result = NSAppleScript(source: source)?.executeAndReturnError(&error)
        return result?.stringValue
    }
}
