// SPDX-License-Identifier: AGPL-3.0-only
import AppKit

enum SystemSettingsPanes {
    enum Pane {
        case accessibility, screenRecording, networkExtensions

        private static let networkExtensionPoint = "com.apple.system_extension.network_extension.extension-point"

        fileprivate var addresses: [String] {
            switch self {
            case .accessibility:
                ["x-apple.systempreferences:com.apple.settings.PrivacySecurity.extension?Privacy_Accessibility",
                 "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility"]
            case .screenRecording:
                ["x-apple.systempreferences:com.apple.settings.PrivacySecurity.extension?Privacy_ScreenCapture",
                 "x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture"]
            case .networkExtensions:
                ["x-apple.systempreferences:com.apple.ExtensionsPreferences?extensionPointIdentifier=\(Self.networkExtensionPoint)"
                    + "&extensionIdentifier=\(NetworkIPC.extensionBundleID)",
                 "x-apple.systempreferences:com.apple.LoginItems-Settings.extension"]
            }
        }
    }

    static func open(_ pane: Pane) {
        for address in pane.addresses {
            if let pane = URL(string: address), NSWorkspace.shared.open(pane) { return }
        }
    }
}
