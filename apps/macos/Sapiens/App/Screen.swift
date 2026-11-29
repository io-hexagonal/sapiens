// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum Screen: Equatable {
    case noInvitation(failure: SessionEngine.Failure?)
    case invited(Invitation)
    case gettingReady(Invitation, failure: SessionEngine.Failure?)
    case linkRefused(LinkRefusal, earlierInvitation: Invitation?)
    case rehearsal(Invitation?, startedAt: Date)
    case session(Invitation, startedAt: Date, endsAt: Date, hasALinkSetAside: Bool)
    case rehearsalReport(ReportTheCandidateSees, reportFile: URL?, failure: SessionEngine.Failure?)
    case report(ReportTheCandidateSees, reportFile: URL?, failure: SessionEngine.Failure?, hasALinkSetAside: Bool)

    init(state: SessionState, failure: SessionEngine.Failure?, reportFile: URL?, linkSetAside: URL?) {
        let hasALinkSetAside = linkSetAside != nil
        switch state {
        case .noInvitation:
            self = .noInvitation(failure: failure.filter {
                switch $0 {
                case .rehearsalNotBegun, .rehearsalEndedWithoutReport: true
                case .sessionNotBegun, .sessionEndedWithoutReport, .reportNotSaved: false
                }
            })
        case .invited(let invitation):
            self = .invited(invitation)
        case .gettingReady(let invitation):
            self = .gettingReady(invitation, failure: failure.filter {
                switch $0 {
                case .sessionNotBegun, .rehearsalNotBegun, .sessionEndedWithoutReport, .rehearsalEndedWithoutReport: true
                case .reportNotSaved: false
                }
            })
        case .linkRefused(let refusal, let earlierInvitation):
            self = .linkRefused(refusal, earlierInvitation: earlierInvitation)
        case .rehearsing(let invitation, let startedAt):
            self = .rehearsal(invitation, startedAt: startedAt)
        case .inSession(let invitation, let startedAt):
            self = .session(invitation, startedAt: startedAt,
                            endsAt: invitation.momentTheMinutesRunOut(startedAt: startedAt),
                            hasALinkSetAside: hasALinkSetAside)
        case .finished(let concluded):
            let reportFailure = failure.filter { if case .reportNotSaved = $0 { true } else { false } }
            let report = ReportTheCandidateSees(of: concluded)
            self = report.session.isRehearsal
                ? .rehearsalReport(report, reportFile: reportFile, failure: reportFailure)
                : .report(report, reportFile: reportFile, failure: reportFailure, hasALinkSetAside: hasALinkSetAside)
        }
    }
}

private extension Optional {
    func filter(_ isKept: (Wrapped) -> Bool) -> Wrapped? {
        flatMap { isKept($0) ? $0 : nil }
    }
}
