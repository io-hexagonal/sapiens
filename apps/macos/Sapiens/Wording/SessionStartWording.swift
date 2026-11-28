// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct SessionStartWording {
    private static let secondsInAnHour: TimeInterval = 60 * 60

    let invitation: Invitation
    let now: Date
    var locale = Locale.current
    var timeZone = TimeZone.current

    private var schedule: ScheduleInWords {
        ScheduleInWords(locale: locale, timeZone: timeZone)
    }

    var howLongItCanRun: String {
        let length = "The session can run for \(invitation.minutes) minutes. You can end it at any time."
        guard let start = invitation.startsAtDate, abs(start.timeIntervalSince(now)) > Self.secondsInAnHour else { return length }
        return "Scheduled for \(schedule.day(of: start)), \(schedule.time(of: start)). \(length)"
    }

    var asksBeforeStarting: Bool {
        guard let start = invitation.startsAtDate else { return false }
        return start.timeIntervalSince(now) > Self.secondsInAnHour
    }

    var whatToWeighBeforeStarting: String {
        guard let start = invitation.startsAtDate else { return "An invitation can be used once." }
        return "The interview is on \(schedule.day(of: start)) at \(schedule.time(of: start)). An invitation can be used once."
    }
}
