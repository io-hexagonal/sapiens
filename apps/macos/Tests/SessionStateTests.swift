// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class SessionStateTests: XCTestCase {
    private typealias Transition = (inout SessionState) throws -> Void

    private let invitation = Invitation.example()
    private let laterInvitation = Invitation.example(id: "AAAAAAAAAAAAAAAAAAAAAA", title: "Staff engineer interview")
    private let start = Date(timeIntervalSince1970: 0)
    private let notALink = LinkRefusal(reason: .missing, problems: ["the link is not an invitation link"])
    private let tooManyMinutes = LinkRefusal(reason: .invalid, problems: ["minutes must be 5 to 480"])

    private func concluded(under invitation: Invitation?, isRehearsal: Bool) throws -> CoreSession.ConcludedSession {
        let session = CoreSession(writtenBy: .example)
        try session.begin(invitation: invitation, startedAt: start, isRehearsal: isRehearsal)
        return try session.conclude(endedAt: start.addingTimeInterval(60), endedBy: .candidate)
    }

    private func everyState() throws -> [SessionState] {
        [
            .noInvitation,
            .invited(invitation),
            .gettingReady(invitation),
            .linkRefused(notALink, earlierInvitation: invitation),
            .rehearsing(nil, startedAt: start),
            .rehearsing(invitation, startedAt: start),
            .inSession(invitation, startedAt: start, endsAt: start.addingTimeInterval(45 * 60)),
            .finished(FinishedReport(of: try concluded(under: invitation, isRehearsal: false))),
            .finished(FinishedReport(of: try concluded(under: invitation, isRehearsal: true))),
        ]
    }

    private func everyState(except isExcepted: (SessionState) -> Bool) throws -> [SessionState] {
        try everyState().filter { !isExcepted($0) }
    }

    private func state(_ state: SessionState, after transition: Transition,
                       file: StaticString = #filePath, line: UInt = #line) -> SessionState {
        var changed = state
        XCTAssertNoThrow(try transition(&changed), "from \(state)", file: file, line: line)
        return changed
    }

    private func assertRefused(_ transition: Transition, from states: [SessionState],
                               file: StaticString = #filePath, line: UInt = #line) {
        for state in states {
            var unchanged = state
            XCTAssertThrowsError(try transition(&unchanged), "from \(state)", file: file, line: line) { error in
                XCTAssertTrue(error is SessionState.TransitionRefused, "\(error)", file: file, line: line)
            }
            XCTAssertEqual(unchanged, state, "a refused transition changes nothing", file: file, line: line)
        }
    }

    func testAnInvitationIsReceivedWheneverNothingIsObservedAndNoReportIsShown() throws {
        let statesThatTakeALink = try everyState().filter(\.takesALink)
        XCTAssertEqual(statesThatTakeALink.count, 4)
        for state in statesThatTakeALink {
            XCTAssertEqual(self.state(state, after: { try $0.receive(self.laterInvitation) }), .invited(laterInvitation))
        }
    }

    func testTheSameInvitationOpenedAgainWhileGettingReadyDoesNotAskForConsentAgain() {
        XCTAssertEqual(state(.gettingReady(invitation), after: { try $0.receive(self.invitation) }), .gettingReady(invitation))
    }

    func testNoLinkIsTakenWhileObservingOrWhileAReportIsShown() throws {
        let busy = try everyState().filter { !$0.takesALink }
        XCTAssertEqual(busy.count, 5)
        assertRefused({ try $0.receive(self.laterInvitation) }, from: busy)
        assertRefused({ try $0.refuseLink(self.notALink) }, from: busy)
    }

    func testARefusedLinkIsHeldWithItsRefusalAndTheInvitationReceivedBeforeIt() throws {
        let refuse: Transition = { try $0.refuseLink(self.tooManyMinutes) }
        XCTAssertEqual(state(.noInvitation, after: refuse), .linkRefused(tooManyMinutes, earlierInvitation: nil))
        XCTAssertEqual(state(.invited(invitation), after: refuse), .linkRefused(tooManyMinutes, earlierInvitation: invitation))
        XCTAssertEqual(state(.gettingReady(invitation), after: refuse), .linkRefused(tooManyMinutes, earlierInvitation: invitation))
        XCTAssertEqual(state(.linkRefused(notALink, earlierInvitation: invitation), after: refuse),
                       .linkRefused(tooManyMinutes, earlierInvitation: invitation))
    }

    func testDismissingARefusedLinkGoesBackToTheInvitationHeldBeforeIt() throws {
        let dismiss: Transition = { try $0.dismissRefusedLink() }
        XCTAssertEqual(state(.linkRefused(notALink, earlierInvitation: invitation), after: dismiss), .invited(invitation))
        XCTAssertEqual(state(.linkRefused(notALink, earlierInvitation: nil), after: dismiss), .noInvitation)
        assertRefused(dismiss, from: try everyState { if case .linkRefused = $0 { true } else { false } })
    }

    func testOnlyAnInvitedCandidateAgreesAndOnlyOneGettingReadyGoesBack() throws {
        XCTAssertEqual(state(.invited(invitation), after: { try $0.agree() }), .gettingReady(invitation))
        assertRefused({ try $0.agree() }, from: try everyState { if case .invited = $0 { true } else { false } })
        XCTAssertEqual(state(.gettingReady(invitation), after: { try $0.backToInvitation() }), .invited(invitation))
        assertRefused({ try $0.backToInvitation() }, from: try everyState { if case .gettingReady = $0 { true } else { false } })
    }

    func testDecliningLeavesTheInvitationFromTheInvitationOrFromGettingReady() throws {
        let decline: Transition = { try $0.decline() }
        XCTAssertEqual(state(.invited(invitation), after: decline), .noInvitation)
        XCTAssertEqual(state(.gettingReady(invitation), after: decline), .noInvitation)
        assertRefused(decline, from: try everyState {
            switch $0 {
            case .invited, .gettingReady: true
            case .noInvitation, .linkRefused, .rehearsing, .inSession, .finished: false
            }
        })
    }

    func testASessionCannotBeginBeforeTheCandidateAgrees() throws {
        let begin: Transition = { try $0.beginSession(at: self.start) { _ in 45 * 60 } }
        XCTAssertEqual(state(.gettingReady(invitation), after: begin),
                       .inSession(invitation, startedAt: start, endsAt: start.addingTimeInterval(45 * 60)))
        assertRefused(begin, from: try everyState { if case .gettingReady = $0 { true } else { false } })
    }

    func testTheCoreIsAskedToBeginOnlyWhatTheStateAllowsAndItsRefusalChangesNothing() throws {
        var askedOfTheCore: [Invitation] = []
        let beginInTheCore: (Invitation) throws -> TimeInterval = { askedOfTheCore.append($0); return 45 * 60 }
        for state in try everyState(except: { if case .gettingReady = $0 { true } else { false } }) {
            var unchanged = state
            XCTAssertThrowsError(try unchanged.beginSession(at: start, inTheCore: beginInTheCore))
        }
        XCTAssertEqual(askedOfTheCore, [], "the core is not asked to begin from a state that cannot")

        struct Refusal: Error {}
        var gettingReady = SessionState.gettingReady(invitation)
        XCTAssertThrowsError(try gettingReady.beginSession(at: start) { _ in throw Refusal() }) { XCTAssertTrue($0 is Refusal) }
        XCTAssertEqual(gettingReady, .gettingReady(invitation))
    }

    func testARehearsalRemembersWhenItStartedAndBeginsAloneOrWhileGettingReady() throws {
        let begin: Transition = { try $0.beginRehearsal(at: self.start) { _ in } }
        XCTAssertEqual(state(.noInvitation, after: begin), .rehearsing(nil, startedAt: start))
        XCTAssertEqual(state(.gettingReady(invitation), after: begin), .rehearsing(invitation, startedAt: start))
        assertRefused(begin, from: try everyState {
            switch $0 {
            case .noInvitation, .gettingReady: true
            case .invited, .linkRefused, .rehearsing, .inSession, .finished: false
            }
        })
    }

    func testOnlyWhatIsBeingObservedFinishesWithItsReport() throws {
        let report = try concluded(under: invitation, isRehearsal: false)
        let finish: Transition = { try $0.finish(with: report) }
        for observing in try everyState().filter(\.isObserving) {
            XCTAssertEqual(state(observing, after: finish), .finished(FinishedReport(of: report)))
        }
        assertRefused(finish, from: try everyState(except: \.isObserving))
    }

    func testWhatEndsWithoutAReportGoesBackToGettingReadyForItsInvitation() throws {
        let end: Transition = { try $0.endWithoutReport() }
        XCTAssertEqual(state(.inSession(invitation, startedAt: start, endsAt: start), after: end), .gettingReady(invitation))
        XCTAssertEqual(state(.rehearsing(invitation, startedAt: start), after: end), .gettingReady(invitation))
        XCTAssertEqual(state(.rehearsing(nil, startedAt: start), after: end), .noInvitation)
        assertRefused(end, from: try everyState(except: \.isObserving))
    }

    func testLeavingTheReportOfARehearsalGoesBackToGettingReadyAndOfASessionToNone() throws {
        let leave: Transition = { try $0.leaveReport() }
        XCTAssertEqual(state(.finished(FinishedReport(of: try concluded(under: invitation, isRehearsal: true))), after: leave), .gettingReady(invitation))
        XCTAssertEqual(state(.finished(FinishedReport(of: try concluded(under: nil, isRehearsal: true))), after: leave), .noInvitation)
        XCTAssertEqual(state(.finished(FinishedReport(of: try concluded(under: invitation, isRehearsal: false))), after: leave), .noInvitation)
        assertRefused(leave, from: try everyState { if case .finished = $0 { true } else { false } })
    }

    func testEveryStateSaysWhichInvitationItHolds() throws {
        XCTAssertNil(SessionState.noInvitation.invitation)
        XCTAssertNil(SessionState.rehearsing(nil, startedAt: start).invitation)
        for state in try everyState() where state != .noInvitation && state != .rehearsing(nil, startedAt: start) {
            XCTAssertEqual(state.invitation, invitation, "\(state)")
        }
    }
}
