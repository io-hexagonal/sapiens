// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class ScreenTests: XCTestCase {
    private let invitation = Invitation.example()
    private let start = Date(timeIntervalSince1970: 0)
    private let file = URL(fileURLWithPath: "/tmp/Senior engineer interview 1970-01-01.sapiens.json")
    private let link = URL(string: "sapiens://invite/abc")
    private let refusal = LinkRefusal(reason: .missing, problems: [])
    private let failures: [SessionEngine.Failure?] = [
        nil, .sessionNotBegun(reason: "a"), .sessionEndedWithoutReport(reason: "b"), .reportNotSaved(reason: "c"),
        .rehearsalNotBegun(reason: "d"), .rehearsalEndedWithoutReport(reason: "e"),
    ]

    private func concluded(isRehearsal: Bool) throws -> CoreSession.ConcludedSession {
        let session = CoreSession(writtenBy: .example)
        try session.begin(invitation: invitation, startedAt: start, isRehearsal: isRehearsal)
        return try session.conclude(endedAt: start.addingTimeInterval(60), endedBy: .candidate)
    }

    private func screens(of state: SessionState) -> [Screen] {
        failures.map { Screen(state: state, failure: $0, reportFile: file, linkSetAside: link) }
    }

    func testWithNoInvitationOnlyARehearsalThatDidNotBeginOrEndedWithoutAReportIsShown() {
        XCTAssertEqual(screens(of: .noInvitation), [
            .noInvitation(failure: nil), .noInvitation(failure: nil), .noInvitation(failure: nil), .noInvitation(failure: nil),
            .noInvitation(failure: .rehearsalNotBegun(reason: "d")), .noInvitation(failure: .rehearsalEndedWithoutReport(reason: "e")),
        ])
    }

    func testGettingReadyShowsASessionOrRehearsalThatDidNotBeginOrEndedWithoutAReport() {
        XCTAssertEqual(screens(of: .gettingReady(invitation)), [
            .gettingReady(invitation, failure: nil), .gettingReady(invitation, failure: .sessionNotBegun(reason: "a")),
            .gettingReady(invitation, failure: .sessionEndedWithoutReport(reason: "b")), .gettingReady(invitation, failure: nil),
            .gettingReady(invitation, failure: .rehearsalNotBegun(reason: "d")),
            .gettingReady(invitation, failure: .rehearsalEndedWithoutReport(reason: "e")),
        ])
    }

    func testTheInvitationTheRefusalAndWhatIsObservedShowNoFailure() {
        XCTAssertEqual(Set(screens(of: .invited(invitation)).map { "\($0)" }).count, 1)
        XCTAssertEqual(screens(of: .invited(invitation)).first, .invited(invitation))
        XCTAssertEqual(screens(of: .linkRefused(refusal, earlierInvitation: invitation)).first,
                       .linkRefused(refusal, earlierInvitation: invitation))
        XCTAssertEqual(screens(of: .rehearsing(nil, startedAt: start)).first, .rehearsal(nil, startedAt: start))
    }

    func testASessionShowsWhenItsMinutesRunOutAndWhetherALinkWasSetAside() {
        XCTAssertEqual(Screen(state: .inSession(invitation, startedAt: start, endsAt: start.addingTimeInterval(45 * 60)), failure: nil, reportFile: nil, linkSetAside: link),
                       .session(invitation, startedAt: start, endsAt: start.addingTimeInterval(45 * 60), hasALinkSetAside: true))
        XCTAssertEqual(Screen(state: .inSession(invitation, startedAt: start, endsAt: start.addingTimeInterval(45 * 60)), failure: nil, reportFile: nil, linkSetAside: nil),
                       .session(invitation, startedAt: start, endsAt: start.addingTimeInterval(45 * 60), hasALinkSetAside: false))
    }

    func testAReportShowsOnlyThatItWasNotSavedAndARehearsalHasItsOwnScreen() throws {
        let session = try concluded(isRehearsal: false)
        XCTAssertEqual(screens(of: .finished(session)).map { screen -> SessionEngine.Failure? in
            guard case .report(_, _, let failure, true) = screen else { return .reportNotSaved(reason: "not a report") }
            return failure
        }, [nil, nil, nil, .reportNotSaved(reason: "c"), nil, nil])

        let rehearsal = try concluded(isRehearsal: true)
        XCTAssertEqual(Screen(state: .finished(rehearsal), failure: .reportNotSaved(reason: "c"), reportFile: file, linkSetAside: nil),
                       .rehearsalReport(ReportTheCandidateSees(of: rehearsal), reportFile: file, failure: .reportNotSaved(reason: "c")))
    }
}
