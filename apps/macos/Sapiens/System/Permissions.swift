// SPDX-License-Identifier: AGPL-3.0-only
import AppKit
import ApplicationServices
import Observation

@Observable
final class Permissions {
    private(set) var accessibility = false

    init() { refresh() }

    func refresh() {
        accessibility = AXIsProcessTrusted()
    }

    func requestAccessibility() {
        let options = ["AXTrustedCheckOptionPrompt": true] as CFDictionary
        _ = AXIsProcessTrustedWithOptions(options)
        if let accessibilityPane = URL(string: "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility") {
            NSWorkspace.shared.open(accessibilityPane)
        }
    }
}
