// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct SessionPanelWording {
    struct Row: Equatable {
        let key: String
        let value: String
        var isNew = false
    }

    let screen: Screen
    let coverage: LiveCoverage

    var statusLine: String? {
        switch screen {
        case .noInvitation, .linkRefused, .rehearsalReport: "No session"
        case .invited(let invitation): "Invited by \(InvitationWording(invitation: invitation).whoIsAsking)"
        case .gettingReady(let invitation, _): "Getting ready for \(InvitationWording(invitation: invitation).whoIsAsking)"
        case .report(_, let reportFile, _, _, _): reportFile == nil ? "Your report could not be saved" : "Your report is ready to send"
        case .rehearsal, .session: nil
        }
    }

    var liveLabel: String? {
        switch screen {
        case .session: SessionWording.running
        case .rehearsal: "Rehearsal"
        case .noInvitation, .invited, .gettingReady, .linkRefused, .rehearsalReport, .report: nil
        }
    }

    func rows(locale: Locale = .current, timeZone: TimeZone = .current) -> [Row] {
        switch screen {
        case .session(let invitation, _, let endsAt, _):
            [Row(key: "For", value: InvitationWording(invitation: invitation).whoIsAsking),
             Row(key: "Ends at", value: TimeOfDay.inWords(endsAt, locale: locale, timeZone: timeZone))] + whatIsNotCovered
        case .rehearsal:
            [Row(key: "For", value: "Nobody")] + whatIsNotCovered
        case .noInvitation, .invited, .gettingReady, .linkRefused, .rehearsalReport, .report:
            []
        }
    }

    private var whatIsNotCovered: [Row] {
        guard !coverage.notCovered.isEmpty else { return [Row(key: "Not covered", value: "Nothing")] }
        let newSinceTheFirstSecond = Set(coverage.notCoveredSinceTheFirstSecond.map(\.what))
        return coverage.notCovered.enumerated().map { place, blindSpot in
            Row(key: place == 0 ? "Not covered" : "", value: blindSpot.what, isNew: newSinceTheFirstSecond.contains(blindSpot.what))
        }
    }
}
