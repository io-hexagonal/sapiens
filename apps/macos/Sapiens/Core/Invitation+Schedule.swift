// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

extension Invitation {
    private static let secondsInAMinute: TimeInterval = 60

    func momentTheMinutesRunOut(startedAt: Date) -> Date {
        startedAt.addingTimeInterval(TimeInterval(minutes) * Self.secondsInAMinute)
    }

    var startsAtDate: Date? {
        UtcTimestamp.moment(startsAt)
    }
}
