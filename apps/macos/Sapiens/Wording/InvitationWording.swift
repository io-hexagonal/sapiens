// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct InvitationWording {
    private static let secondsInAMinute: TimeInterval = 60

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

    func titleAndSchedule(locale: Locale = .current, timeZone: TimeZone = .current) -> String {
        guard let start = invitation.startsAtDate else { return "\(invitation.title)." }
        let end = start.addingTimeInterval(TimeInterval(invitation.minutes) * Self.secondsInAMinute)
        let schedule = ScheduleInWords(locale: locale, timeZone: timeZone)
        return "\(invitation.title). \(schedule.day(of: start)), \(schedule.time(of: start)) to \(schedule.time(of: end)), your time."
    }
}
