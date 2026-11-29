// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct SessionWording {
    static let running = "Session running"

    static func whatTheReportWillSay(endingAt moment: Date, locale: Locale = .current, timeZone: TimeZone = .current) -> String {
        "The report will say that you ended it, at \(TimeOfDay.inWords(moment, locale: locale, timeZone: timeZone))."
    }

    static func runningUntil(_ endsAt: Date, locale: Locale = .current, timeZone: TimeZone = .current) -> String {
        "Session running until \(TimeOfDay.inWords(endsAt, locale: locale, timeZone: timeZone))"
    }

    let invitation: Invitation
    let endsAt: Date

    var forWhom: String {
        "For \(InvitationWording(invitation: invitation).whoIsAsking)"
    }

    func whenItEnds(locale: Locale = .current, timeZone: TimeZone = .current) -> String {
        "The session ends at \(TimeOfDay.inWords(endsAt, locale: locale, timeZone: timeZone))"
    }
}
