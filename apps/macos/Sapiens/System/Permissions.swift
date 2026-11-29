// SPDX-License-Identifier: AGPL-3.0-only
import ApplicationServices

enum Permissions {
    static func askForAccessibility() {
        let options = ["AXTrustedCheckOptionPrompt": true] as CFDictionary
        _ = AXIsProcessTrustedWithOptions(options)
        SystemSettingsPanes.open(.accessibility)
    }

    static func askForScreenRecording() {
        _ = CGRequestScreenCaptureAccess()
        SystemSettingsPanes.open(.screenRecording)
    }
}
