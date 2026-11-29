// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct ReportTheCandidateSees: Equatable {
    let invitation: Invitation?
    let session: SessionSummary
    let notCovered: [BlindSpot]

    init(of concluded: CoreSession.ConcludedSession) {
        invitation = concluded.report.invitation
        session = concluded.report.session
        notCovered = concluded.report.notCovered
    }
}
