// SPDX-License-Identifier: AGPL-3.0-only
import AppKit

enum SystemSettingsPanes {
    enum Pane {
        case accessibility, screenRecording, networkExtensions

        fileprivate var addresses: [String] {
            switch self {
            case .accessibility:
                ["x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility"]
            case .screenRecording:
                ["x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture"]
            case .networkExtensions:
                ["x-apple.systempreferences:com.apple.ExtensionsPreferences?extensionPointIdentifier=com.apple.system_extension.network_extension.extension-point",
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
