// SPDX-License-Identifier: AGPL-3.0-only
import ApplicationServices
import Observation

@Observable
final class Permissions {
    private(set) var accessibility = false

    init() { refresh() }

    func refresh() {
        accessibility = AXIsProcessTrusted()
    }

    func askForAccessibility() {
        let options = ["AXTrustedCheckOptionPrompt": true] as CFDictionary
        _ = AXIsProcessTrustedWithOptions(options)
        SystemSettingsPanes.open(.accessibility)
    }

    func askForScreenRecording() {
        _ = CGRequestScreenCaptureAccess()
        SystemSettingsPanes.open(.screenRecording)
    }
}
