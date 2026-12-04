// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum SessionState: Equatable {
    case noInvitation
    case invited(Invitation)
    case gettingReady(Invitation)
    case linkRefused(LinkRefusal, earlierInvitation: Invitation?)
    case rehearsing(Invitation?, startedAt: Date)
    case inSession(Invitation, startedAt: Date, endsAt: Date)
    case finished(CoreSession.ConcludedSession)

    struct TransitionRefused: Error {}

    var invitation: Invitation? {
        switch self {
        case .noInvitation: nil
        case .invited(let invitation), .gettingReady(let invitation): invitation
        case .linkRefused(_, let earlierInvitation): earlierInvitation
        case .rehearsing(let invitation, _): invitation
        case .inSession(let invitation, _, _): invitation
        case .finished(let concluded): concluded.report.invitation
        }
    }

    var isObserving: Bool {
        switch self {
        case .rehearsing, .inSession: true
        case .noInvitation, .invited, .gettingReady, .linkRefused, .finished: false
        }
    }

    var takesALink: Bool {
        switch self {
        case .noInvitation, .invited, .gettingReady, .linkRefused: true
        case .rehearsing, .inSession, .finished: false
        }
    }

    mutating func receive(_ invitation: Invitation) throws {
        try refuseUnlessTakingALink()
        if case .gettingReady(let agreed) = self, agreed.id == invitation.id { return }
        self = .invited(invitation)
    }

    mutating func refuseLink(_ refusal: LinkRefusal) throws {
        try refuseUnlessTakingALink()
        self = .linkRefused(refusal, earlierInvitation: invitation)
    }

    mutating func dismissRefusedLink() throws {
        guard case .linkRefused(_, let earlierInvitation) = self else { throw TransitionRefused() }
        self = earlierInvitation.map(SessionState.invited) ?? .noInvitation
    }

    mutating func agree() throws {
        guard case .invited(let invitation) = self else { throw TransitionRefused() }
        self = .gettingReady(invitation)
    }

    mutating func backToInvitation() throws {
        guard case .gettingReady(let invitation) = self else { throw TransitionRefused() }
        self = .invited(invitation)
    }

    mutating func decline() throws {
        switch self {
        case .invited, .gettingReady: self = .noInvitation
        case .noInvitation, .linkRefused, .rehearsing, .inSession, .finished: throw TransitionRefused()
        }
    }

#if DEBUG
    mutating func beginRehearsal(at startedAt: Date, inTheCore begin: (Invitation?) throws -> Void) throws {
        let invitation: Invitation?
        switch self {
        case .noInvitation: invitation = nil
        case .gettingReady(let agreed): invitation = agreed
        case .invited, .linkRefused, .rehearsing, .inSession, .finished: throw TransitionRefused()
        }
        try begin(invitation)
        self = .rehearsing(invitation, startedAt: startedAt)
    }
#endif

    mutating func beginSession(at startedAt: Date, inTheCore begin: (Invitation) throws -> TimeInterval) throws {
        guard case .gettingReady(let invitation) = self else { throw TransitionRefused() }
        let secondsUntilItsMinutesRunOut = try begin(invitation)
        self = .inSession(invitation, startedAt: startedAt, endsAt: startedAt.addingTimeInterval(secondsUntilItsMinutesRunOut))
    }

    mutating func finish(with concluded: CoreSession.ConcludedSession) throws {
        try refuseUnlessObserving()
        self = .finished(concluded)
    }

    mutating func endWithoutReport() throws {
        try refuseUnlessObserving()
        self = Self.waiting(with: invitation)
    }

    mutating func leaveReport() throws {
        guard case .finished(let concluded) = self else { throw TransitionRefused() }
        self = Self.waiting(with: concluded.report.session.isRehearsal ? concluded.report.invitation : nil)
    }

    private func refuseUnlessTakingALink() throws {
        if !takesALink { throw TransitionRefused() }
    }

    private func refuseUnlessObserving() throws {
        if !isObserving { throw TransitionRefused() }
    }

    private static func waiting(with invitation: Invitation?) -> SessionState {
        invitation.map(SessionState.gettingReady) ?? .noInvitation
    }
}
