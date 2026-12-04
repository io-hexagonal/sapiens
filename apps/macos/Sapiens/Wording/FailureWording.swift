// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct FailureWording: Equatable {
    let leadIn: String
    let statement: String

    static let rehearsalNotBegun = FailureWording(leadIn: "The rehearsal could not start.", statement: "Nothing was observed.")

    static let rehearsalEndedWithoutReport = FailureWording(
        leadIn: "The rehearsal ended without a report.", statement: "Nothing of it was kept.")

    static let sessionNotBegun = FailureWording(leadIn: "The session could not start.", statement: "Nothing was observed.")

    static func sessionEndedWithoutReport(under invitation: Invitation) -> FailureWording {
        FailureWording(leadIn: "The session ended without a report.",
                       statement: "Nothing of it was kept, and this invitation can still be used. Tell \(invitation.interviewer) what happened.")
    }

    static func reasonOfASessionCutOff(startedAt: Date, locale: Locale = .current, timeZone: TimeZone = .current) -> String {
        "It started at \(TimeOfDay.inWords(startedAt, locale: locale, timeZone: timeZone)), and Sapiens stopped before it ended, "
            + "for instance because the Mac shut down or Sapiens was forced to quit."
    }

    static func panel(for failure: SessionEngine.Failure, under invitation: Invitation?) -> FailureWording? {
        switch failure {
        case .rehearsalNotBegun: rehearsalNotBegun
        case .rehearsalEndedWithoutReport: rehearsalEndedWithoutReport
        case .sessionNotBegun: sessionNotBegun
        case .sessionEndedWithoutReport: invitation.map(sessionEndedWithoutReport(under:))
        case .reportNotSaved: nil
        }
    }
}
