// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class ScreenTests: XCTestCase {
    private let invitation = Invitation.example()
    private let start = Date(timeIntervalSince1970: 0)
    private let link = URL(string: "sapiens://invite/abc")
    private let refusal = LinkRefusal(reason: .missing, problems: [])
    private let failures: [SessionEngine.Failure?] = [
        nil, .sessionNotBegun(reason: "a"), .sessionEndedWithoutReport(reason: "b"), .reportNotSaved(reason: "c"),
        .rehearsalNotBegun(reason: "d"), .rehearsalEndedWithoutReport(reason: "e"),
    ]

    private var folder: URL!

    override func setUpWithError() throws {
        folder = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
    }

    override func tearDownWithError() throws {
        try? FileManager.default.removeItem(at: folder)
    }

    private func concluded(isRehearsal: Bool) throws -> CoreSession.ConcludedSession {
        let session = CoreSession(writtenBy: .example)
        try session.begin(invitation: invitation, startedAt: start, isRehearsal: isRehearsal)
        return try session.conclude(endedAt: start.addingTimeInterval(60), endedBy: .candidate)
    }

    private func savedReport(isRehearsal: Bool, sending: ReportSending = .notAskedFor) throws -> FinishedReport {
        var report = FinishedReport(of: try concluded(isRehearsal: isRehearsal))
        try report.save(in: ReportFiles(folder: folder))
        report.sending = sending
        return report
    }

    private func screens(of state: SessionState) -> [Screen] {
        failures.map { Screen(state: state, failure: $0, linkSetAside: link) }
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
        XCTAssertEqual(Screen(state: .inSession(invitation, startedAt: start, endsAt: start.addingTimeInterval(45 * 60)), failure: nil, linkSetAside: link),
                       .session(invitation, startedAt: start, endsAt: start.addingTimeInterval(45 * 60), hasALinkSetAside: true))
        XCTAssertEqual(Screen(state: .inSession(invitation, startedAt: start, endsAt: start.addingTimeInterval(45 * 60)), failure: nil, linkSetAside: nil),
                       .session(invitation, startedAt: start, endsAt: start.addingTimeInterval(45 * 60), hasALinkSetAside: false))
    }

    func testAReportShowsOnlyThatItWasNotSavedAndARehearsalHasItsOwnScreen() throws {
        let session = try savedReport(isRehearsal: false)
        XCTAssertEqual(screens(of: .finished(session)).map { screen -> SessionEngine.Failure? in
            guard case .report(_, _, let failure, true, _) = screen else { return .reportNotSaved(reason: "not a report") }
            return failure
        }, [nil, nil, nil, .reportNotSaved(reason: "c"), nil, nil])

        let rehearsal = try savedReport(isRehearsal: true)
        XCTAssertEqual(Screen(state: .finished(rehearsal), failure: .reportNotSaved(reason: "c"), linkSetAside: nil),
                       .rehearsalReport(ReportTheCandidateSees(of: rehearsal.concluded), reportFile: rehearsal.file, failure: .reportNotSaved(reason: "c")))
    }

    func testTheReportScreenIsGivenTheFileAndWhatCameOfSendingFromTheFinishedReport() throws {
        let finished = try savedReport(isRehearsal: false, sending: .draftOpened)
        XCTAssertNotNil(finished.file)
        XCTAssertEqual(Screen(state: .finished(finished), failure: nil, linkSetAside: nil),
                       .report(ReportTheCandidateSees(of: finished.concluded), reportFile: finished.file, failure: nil, hasALinkSetAside: false,
                               sending: .draftOpened))
        XCTAssertEqual(Screen(state: .finished(FinishedReport(of: finished.concluded)), failure: nil, linkSetAside: nil),
                       .report(ReportTheCandidateSees(of: finished.concluded), reportFile: nil, failure: nil, hasALinkSetAside: false,
                               sending: .notAskedFor))
    }
}
