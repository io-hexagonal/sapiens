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

    var questionBeforeStartingEarly: String {
        howFarAwayTheInterviewIs ?? "Start the session now?"
    }

    var howFarAwayTheInterviewIs: String? {
        guard let start = invitation.startsAtDate, start > now else { return nil }
        let formatter = RelativeDateTimeFormatter()
        formatter.locale = locale
        formatter.unitsStyle = .full
        formatter.dateTimeStyle = .named
        return "The interview starts \(formatter.localizedString(for: start, relativeTo: now))"
    }

    var whatToWeighBeforeStarting: String {
        let useOnce = "An invitation can be used once. If you start now, there will be no session left for the interview."
        guard let start = invitation.startsAtDate else { return useOnce }
        return "It is on \(schedule.day(of: start)) at \(schedule.time(of: start)), your time. \(useOnce)"
    }
}
