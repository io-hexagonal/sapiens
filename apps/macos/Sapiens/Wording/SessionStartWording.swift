// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct SessionStartWording {
    private static let mostSecondsFromTheScheduleToLeaveItUnsaid: TimeInterval = 60 * 60

    let invitation: Invitation
    let now: Date
    var locale = Locale.current
    var timeZone = TimeZone.current

    private var schedule: ScheduleInWords {
        ScheduleInWords(locale: locale, timeZone: timeZone)
    }

    var howLongItCanRun: String {
        let length = "The session can run for \(invitation.minutes) minutes. You can end it at any time."
        guard let start = invitation.startsAtDate, abs(start.timeIntervalSince(now)) > Self.mostSecondsFromTheScheduleToLeaveItUnsaid else { return length }
        return "Scheduled for \(schedule.day(of: start)), \(schedule.time(of: start)). \(length)"
    }

    func whatCanStartWithout(networkObserver: NetworkObserverState) -> String? {
        ReasonToAskBeforeStarting.isWithoutTheNetworkObserver(at: invitation.level, networkObserver)
            ? "You can also start the session without the network observer." : nil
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
        let whatStartingNowLeaves = "A session you start now will have ended before the interview. For the interview you would open the invitation link again and start another."
        guard let start = invitation.startsAtDate else { return whatStartingNowLeaves }
        return "It is on \(schedule.day(of: start)) at \(schedule.time(of: start)), your time. \(whatStartingNowLeaves)"
    }
}
