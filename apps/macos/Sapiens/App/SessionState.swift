// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum SessionState: Equatable {
    case noInvitation
    case invited(Invitation)
    case linkRefused(reason: String, earlierInvitation: Invitation?)
    case rehearsing(Invitation?)
    case inSession(Invitation, startedAt: Date)
    case finished(CoreSession.ConcludedSession)

    struct TransitionRefused: Error {}

    var invitation: Invitation? {
        switch self {
        case .noInvitation: nil
        case .invited(let invitation): invitation
        case .linkRefused(_, let earlierInvitation): earlierInvitation
        case .rehearsing(let invitation): invitation
        case .inSession(let invitation, _): invitation
        case .finished(let concluded): concluded.report.invitation
        }
    }

    mutating func receive(_ invitation: Invitation) throws {
        try refuseWhileObserving()
        self = .invited(invitation)
    }

    mutating func refuseLink(because reason: String) throws {
        try refuseWhileObserving()
        self = .linkRefused(reason: reason, earlierInvitation: invitationStillToBeUsed)
    }

    mutating func dismissRefusedLink() throws {
        guard case .linkRefused(_, let earlierInvitation) = self else { throw TransitionRefused() }
        self = Self.waiting(with: earlierInvitation)
    }

    mutating func beginRehearsal() throws {
        switch self {
        case .noInvitation: self = .rehearsing(nil)
        case .invited(let invitation): self = .rehearsing(invitation)
        case .linkRefused, .rehearsing, .inSession, .finished: throw TransitionRefused()
        }
    }

    mutating func beginSession(at startedAt: Date) throws {
        guard case .invited(let invitation) = self else { throw TransitionRefused() }
        self = .inSession(invitation, startedAt: startedAt)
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
        guard case .finished = self else { throw TransitionRefused() }
        self = Self.waiting(with: invitationStillToBeUsed)
    }

    private var isObserving: Bool {
        switch self {
        case .rehearsing, .inSession: true
        case .noInvitation, .invited, .linkRefused, .finished: false
        }
    }

    private var invitationStillToBeUsed: Invitation? {
        guard case .finished(let concluded) = self else { return invitation }
        return concluded.report.session.isRehearsal ? concluded.report.invitation : nil
    }

    private func refuseWhileObserving() throws {
        if isObserving { throw TransitionRefused() }
    }

    private func refuseUnlessObserving() throws {
        if !isObserving { throw TransitionRefused() }
    }

    private static func waiting(with invitation: Invitation?) -> SessionState {
        invitation.map(SessionState.invited) ?? .noInvitation
    }
}
