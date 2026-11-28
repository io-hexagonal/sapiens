// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class SessionStateTests: XCTestCase {
    private typealias Transition = (inout SessionState) throws -> Void

    private let invitation = Invitation.example()
    private let laterInvitation = Invitation.example(title: "Staff engineer interview")
    private let start = Date(timeIntervalSince1970: 0)

    private func concluded(under invitation: Invitation?, isRehearsal: Bool) throws -> CoreSession.ConcludedSession {
        let session = CoreSession()
        try session.begin(invitation: invitation, startedAt: start, isRehearsal: isRehearsal)
        return try session.conclude(endedAt: start.addingTimeInterval(60), endedBy: .candidate)
    }

    private func everyState() throws -> [SessionState] {
        [
            .noInvitation,
            .invited(invitation),
            .linkRefused(reason: "the link is not an invitation link", earlierInvitation: invitation),
            .rehearsing(nil),
            .rehearsing(invitation),
            .inSession(invitation, startedAt: start),
            .finished(try concluded(under: invitation, isRehearsal: false)),
            .finished(try concluded(under: invitation, isRehearsal: true)),
        ]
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

    private func isObserving(_ state: SessionState) -> Bool {
        switch state {
        case .rehearsing, .inSession: true
        case .noInvitation, .invited, .linkRefused, .finished: false
        }
    }

    func testAnInvitationIsReceivedWheneverNothingIsBeingObserved() throws {
        let statesThatTakeALink = try everyState().filter { !isObserving($0) }
        XCTAssertEqual(statesThatTakeALink.count, 5)
        for state in statesThatTakeALink {
            XCTAssertEqual(self.state(state, after: { try $0.receive(self.laterInvitation) }), .invited(laterInvitation))
        }
    }

    func testNoLinkIsTakenWhileRehearsingOrInSession() throws {
        let observing = try everyState().filter(isObserving)
        XCTAssertEqual(observing.count, 3)
        assertRefused({ try $0.receive(self.laterInvitation) }, from: observing)
        assertRefused({ try $0.refuseLink(because: "the link is not an invitation link") }, from: observing)
    }

    func testARefusedLinkIsHeldWithItsReasonAndTheInvitationReceivedBeforeIt() throws {
        let refuse: Transition = { try $0.refuseLink(because: "minutes must be 5 to 480") }
        XCTAssertEqual(state(.noInvitation, after: refuse), .linkRefused(reason: "minutes must be 5 to 480", earlierInvitation: nil))
        XCTAssertEqual(state(.invited(invitation), after: refuse),
                       .linkRefused(reason: "minutes must be 5 to 480", earlierInvitation: invitation))
        XCTAssertEqual(state(.linkRefused(reason: "the link is not an invitation link", earlierInvitation: invitation), after: refuse),
                       .linkRefused(reason: "minutes must be 5 to 480", earlierInvitation: invitation))
    }

    func testARefusedLinkAfterAReportKeepsOnlyAnInvitationThatWasRehearsed() throws {
        let refuse: Transition = { try $0.refuseLink(because: "the link is not an invitation link") }
        XCTAssertEqual(state(.finished(try concluded(under: invitation, isRehearsal: true)), after: refuse).invitation, invitation)
        XCTAssertNil(state(.finished(try concluded(under: invitation, isRehearsal: false)), after: refuse).invitation)
    }

    func testDismissingARefusedLinkGoesBackToWhatWasHeldBeforeIt() throws {
        let dismiss: Transition = { try $0.dismissRefusedLink() }
        XCTAssertEqual(state(.linkRefused(reason: "no", earlierInvitation: invitation), after: dismiss), .invited(invitation))
        XCTAssertEqual(state(.linkRefused(reason: "no", earlierInvitation: nil), after: dismiss), .noInvitation)
        assertRefused(dismiss, from: try everyState().filter { if case .linkRefused = $0 { false } else { true } })
    }

    func testOnlyAnInvitedCandidateBeginsASession() throws {
        let begin: Transition = { try $0.beginSession(at: self.start) }
        XCTAssertEqual(state(.invited(invitation), after: begin), .inSession(invitation, startedAt: start))
        assertRefused(begin, from: try everyState().filter { if case .invited = $0 { false } else { true } })
    }

    func testARehearsalBeginsWithOrWithoutAnInvitationAndFromNowhereElse() throws {
        let begin: Transition = { try $0.beginRehearsal() }
        XCTAssertEqual(state(.noInvitation, after: begin), .rehearsing(nil))
        XCTAssertEqual(state(.invited(invitation), after: begin), .rehearsing(invitation))
        assertRefused(begin, from: try everyState().filter {
            switch $0 {
            case .noInvitation, .invited: false
            case .linkRefused, .rehearsing, .inSession, .finished: true
            }
        })
    }

    func testOnlyWhatIsBeingObservedFinishesWithItsReport() throws {
        let report = try concluded(under: invitation, isRehearsal: false)
        let finish: Transition = { try $0.finish(with: report) }
        for observing in try everyState().filter(isObserving) {
            XCTAssertEqual(state(observing, after: finish), .finished(report))
        }
        assertRefused(finish, from: try everyState().filter { !isObserving($0) })
    }

    func testWhatEndsWithoutAReportGoesBackToItsInvitation() throws {
        let end: Transition = { try $0.endWithoutReport() }
        XCTAssertEqual(state(.inSession(invitation, startedAt: start), after: end), .invited(invitation))
        XCTAssertEqual(state(.rehearsing(invitation), after: end), .invited(invitation))
        XCTAssertEqual(state(.rehearsing(nil), after: end), .noInvitation)
        assertRefused(end, from: try everyState().filter { !isObserving($0) })
    }

    func testLeavingTheReportOfARehearsalGoesBackToItsInvitationAndOfASessionToNone() throws {
        let leave: Transition = { try $0.leaveReport() }
        XCTAssertEqual(state(.finished(try concluded(under: invitation, isRehearsal: true)), after: leave), .invited(invitation))
        XCTAssertEqual(state(.finished(try concluded(under: nil, isRehearsal: true)), after: leave), .noInvitation)
        XCTAssertEqual(state(.finished(try concluded(under: invitation, isRehearsal: false)), after: leave), .noInvitation)
        assertRefused(leave, from: try everyState().filter { if case .finished = $0 { false } else { true } })
    }

    func testEveryStateSaysWhichInvitationItHolds() throws {
        XCTAssertNil(SessionState.noInvitation.invitation)
        XCTAssertNil(SessionState.rehearsing(nil).invitation)
        for state in try everyState() where state != .noInvitation && state != .rehearsing(nil) {
            XCTAssertEqual(state.invitation, invitation, "\(state)")
        }
    }
}
