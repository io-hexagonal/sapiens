// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

final class WorkMacOSMustNotNapThrough {
    private var activity: NSObjectProtocol?

    var isUnderway: Bool { activity != nil }

    func begin(reason: String) {
        guard activity == nil else { return }
        activity = ProcessInfo.processInfo.beginActivity(options: [.userInitiated, .idleSystemSleepDisabled], reason: reason)
    }

    func end() {
        activity.map(ProcessInfo.processInfo.endActivity)
        activity = nil
    }

    deinit {
        end()
    }
}
