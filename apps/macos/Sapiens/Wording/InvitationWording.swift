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
        switch policy {
        case .notAllowed: "AI tools are not allowed."
        case .allowedIfDisclosed: "AI tools are allowed if they are disclosed."
        case .allowed: "AI tools are allowed."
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

    var howTheReportTravels: String {
        "When the session ends, Sapiens saves a report as a file on your computer. You read it first, and then you send it to \(invitation.interviewer). Nothing is sent while the session runs."
    }

    var whatIsObserved: [String] {
        Self.whatIsObserved(at: invitation.level)
    }

    func titleAndSchedule(locale: Locale = .current, timeZone: TimeZone = .current) -> String {
        guard let start = invitation.startsAtDate else { return "\(invitation.title)." }
        let end = start.addingTimeInterval(TimeInterval(invitation.minutes) * Self.secondsInAMinute)
        let day = DateFormatter()
        day.locale = locale
        day.timeZone = timeZone
        day.setLocalizedDateFormatFromTemplate("EEEEdMMMM")
        let time = DateFormatter()
        time.locale = locale
        time.timeZone = timeZone
        time.dateStyle = .none
        time.timeStyle = .short
        return "\(invitation.title). \(day.string(from: start)), \(time.string(from: start)) to \(time.string(from: end)), your time."
    }
}
