// SPDX-License-Identifier: AGPL-3.0-only
import CoreGraphics
import Foundation

enum IdleMonitor {
    private static let anyInputEvent = CGEventType(rawValue: ~0)!

    static var wholeSecondsSinceTheLastInput: UInt32 {
        let seconds = CGEventSource.secondsSinceLastEventType(.combinedSessionState, eventType: anyInputEvent)
        return UInt32(exactly: seconds.rounded(.down)) ?? 0
    }
}
