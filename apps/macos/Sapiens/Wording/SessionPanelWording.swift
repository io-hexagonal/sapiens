// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct SessionPanelWording {
    struct Row: Equatable {
        let key: String
        let value: String
        var isNew = false
    }

    let screen: Screen
    let live: LiveEvidence

    var statusLine: String? {
        switch screen {
        case .noInvitation, .linkRefused, .rehearsalReport: "No session"
        case .invited(let invitation): "Invited by \(InvitationWording(invitation: invitation).whoIsAsking)"
        case .gettingReady(let invitation, _): "Getting ready for \(InvitationWording(invitation: invitation).whoIsAsking)"
        case .report(_, let reportFile, _, _): reportFile == nil ? "Your report could not be saved" : "Your report is ready to send"
        case .rehearsal, .session: nil
        }
    }

    var liveLabel: String? {
        switch screen {
        case .session: "Session running"
        case .rehearsal: "Rehearsal"
        case .noInvitation, .invited, .gettingReady, .linkRefused, .rehearsalReport, .report: nil
        }
    }

    func rows(locale: Locale = .current, timeZone: TimeZone = .current) -> [Row] {
        switch screen {
        case .session(let invitation, _, let endsAt, _):
            [Row(key: "For", value: InvitationWording(invitation: invitation).whoIsAsking),
             Row(key: "Ends at", value: TimeOfDay.inWords(endsAt, locale: locale, timeZone: timeZone))] + whatIsSeen
        case .rehearsal:
            [Row(key: "For", value: "Nobody")] + whatIsSeen
        case .noInvitation, .invited, .gettingReady, .linkRefused, .rehearsalReport, .report:
            []
        }
    }

    private var whatIsSeen: [Row] {
        let evidence = LiveEvidenceWording(live)
        let findings = evidence.appsWithAFinding.map { "\($0.name): \($0.finding.label)" }
        let notCovered = evidence.notCoveredLines.enumerated().map { place, line in
            Row(key: place == 0 ? "Not covered" : "", value: line.what, isNew: line.isNewSinceTheFirstSecond)
        }
        return [Row(key: "Findings", value: findings.isEmpty ? "None" : findings.joined(separator: "\n"))]
            + (notCovered.isEmpty ? [Row(key: "Not covered", value: "Nothing")] : notCovered)
    }
}
