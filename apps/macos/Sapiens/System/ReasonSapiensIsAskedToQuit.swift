// SPDX-License-Identifier: AGPL-3.0-only
import AppKit
import CoreServices

enum ReasonSapiensIsAskedToQuit {
    private static let reasonsTheMacLogsOutOrShutsDown: [OSType] = [
        kAELogOut, kAEReallyLogOut, kAEShowRestartDialog, kAEShowShutdownDialog, kAERestart, kAEShutDown,
    ].map { OSType($0) }

    static var isTheMacLoggingOutOrShuttingDown: Bool {
        guard let reason = NSAppleEventManager.shared().currentAppleEvent?
            .attributeDescriptor(forKeyword: AEKeyword(kAEQuitReason))?.enumCodeValue else { return false }
        return reasonsTheMacLogsOutOrShutsDown.contains(reason)
    }
}
