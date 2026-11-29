// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct InvitationWording {
    private static let observedAtEveryLevel = [
        "Which apps are running and in use",
        "Windows that hide from screen sharing",
        "Which apps use the microphone",
        "How much you type and click, as counts",
    ]
    private static let observedOnlyAtTheFullLevel = "Which services apps contact, once you approve it with your password"
    private static let secondsInAMinute: TimeInterval = 60

    static let whatIsNeverRead = [
        "Your screen, or anything in a window",
        "What you type or say",
        "Window titles or web addresses",
        "Anything outside the session",
    ]

    static func whatIsObserved(at level: ObservationLevel) -> [String] {
        switch level {
        case .standard: observedAtEveryLevel
        case .full: observedAtEveryLevel + [observedOnlyAtTheFullLevel]
        }
    }

    static func inWords(_ policy: Policy) -> String {
        sentence(for: policy).plain
    }

    static func sentence(for policy: Policy) -> EmphasisedSentence {
        switch policy {
        case .notAllowed: EmphasisedSentence(before: "AI tools are ", emphasised: "not", after: " allowed.")
        case .allowedIfDisclosed: EmphasisedSentence("AI tools are allowed if they are disclosed.")
        case .allowed: EmphasisedSentence("AI tools are allowed.")
        }
    }

    let invitation: Invitation

    var whoIsAsking: String {
        "\(invitation.interviewer) at \(invitation.company)"
    }

    var askerLine: String {
        "\(whoIsAsking) is asking"
    }

    var policyLeadIn: String {
        "\(invitation.company)'s policy for this interview:"
    }

    var policy: String {
        Self.inWords(invitation.policy)
    }

    var policySentence: EmphasisedSentence {
        Self.sentence(for: invitation.policy)
    }

    var howTheReportTravels: String {
        "When the session ends, Sapiens saves a report as a file on your computer, sealed so that only \(invitation.interviewer) can open it. You send it yourself, in an email Sapiens drafts for you. Nothing is sent while the session runs."
    }

    var whatIsObserved: [String] {
        Self.whatIsObserved(at: invitation.level)
    }

    func titleAndSchedule(locale: Locale = .current, timeZone: TimeZone = .current) -> String {
        guard let start = invitation.startsAtDate else { return "\(invitation.title)." }
        let end = start.addingTimeInterval(TimeInterval(invitation.minutes) * Self.secondsInAMinute)
        let schedule = ScheduleInWords(locale: locale, timeZone: timeZone)
        return "\(invitation.title). \(schedule.day(of: start)), \(schedule.time(of: start)) to \(schedule.time(of: end)), your time."
    }
}
