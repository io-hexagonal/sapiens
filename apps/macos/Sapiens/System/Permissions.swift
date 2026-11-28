// SPDX-License-Identifier: AGPL-3.0-only
import AppKit
import ApplicationServices
import Observation

/// The macOS privacy permissions the collectors depend on.
@Observable
final class Permissions {
    /// Needed for window titles and browser URLs.
    private(set) var accessibility = false
    /// Needed for screenshots and screen recording.
    private(set) var screenRecording = false

    init() { refresh() }

    func refresh() {
        accessibility = AXIsProcessTrusted()
        screenRecording = CGPreflightScreenCaptureAccess()
    }

    func requestAccessibility() {
        let options = ["AXTrustedCheckOptionPrompt": true] as CFDictionary
        _ = AXIsProcessTrustedWithOptions(options)
        openSettings("Privacy_Accessibility")
    }

    func requestScreenRecording() {
        if !CGRequestScreenCaptureAccess() {
            openSettings("Privacy_ScreenCapture")
        }
    }

    private func openSettings(_ pane: String) {
        if let url = URL(string: "x-apple.systempreferences:com.apple.preference.security?\(pane)") {
            NSWorkspace.shared.open(url)
        }
    }
}
