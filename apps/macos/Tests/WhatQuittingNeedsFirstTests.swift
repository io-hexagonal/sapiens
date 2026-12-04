// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class WhatQuittingNeedsFirstTests: XCTestCase {
    private static let start = Date(timeIntervalSince1970: 0)

    private func finished(isRehearsal: Bool) throws -> SessionState {
        let session = CoreSession(writtenBy: .example)
        try session.begin(invitation: .example(), startedAt: Self.start, isRehearsal: isRehearsal)
        return .finished(FinishedReport(of: try session.conclude(endedAt: Self.start.addingTimeInterval(60), endedBy: .candidate)))
    }

    private func whatQuittingNeedsFirst(in state: SessionState, holdsTheReportOfASessionThatIsNotSaved: Bool = false,
                                        isTheMacLoggingOutOrShuttingDown: Bool = false) -> WhatQuittingNeedsFirst {
        WhatQuittingNeedsFirst(state: state, holdsTheReportOfASessionThatIsNotSaved: holdsTheReportOfASessionThatIsNotSaved,
                               isTheMacLoggingOutOrShuttingDown: isTheMacLoggingOutOrShuttingDown)
    }

    func testQuittingDuringASessionIsAskedAboutUnlessTheMacIsLoggingOutOrShuttingDown() {
        let running = SessionState.inSession(.example(), startedAt: Self.start, endsAt: Self.start.addingTimeInterval(45 * 60))
        XCTAssertEqual(whatQuittingNeedsFirst(in: running), .askingWhetherToEndTheSession)
        XCTAssertEqual(whatQuittingNeedsFirst(in: running, isTheMacLoggingOutOrShuttingDown: true), .endingWithoutAsking,
                       "logging out or shutting down ends the session and is not held up by a question")
    }

    func testQuittingDuringARehearsalEndsItWithoutAQuestionBecauseARehearsalIsNeverSent() {
        XCTAssertEqual(whatQuittingNeedsFirst(in: .rehearsing(nil, startedAt: Self.start)), .endingWithoutAsking)
        XCTAssertEqual(whatQuittingNeedsFirst(in: .rehearsing(.example(), startedAt: Self.start), isTheMacLoggingOutOrShuttingDown: true), .endingWithoutAsking)
    }

    func testQuittingWhileTheOnlyCopyOfAReportIsInMemoryIsAskedAboutEvenWhenTheMacIsLoggingOutOrShuttingDown() throws {
        let report = try finished(isRehearsal: false)
        XCTAssertEqual(whatQuittingNeedsFirst(in: report), .nothing, "a saved report needs nothing")
        XCTAssertEqual(whatQuittingNeedsFirst(in: report, holdsTheReportOfASessionThatIsNotSaved: true), .askingAboutTheReportThatIsNotSaved)
        XCTAssertEqual(whatQuittingNeedsFirst(in: report, holdsTheReportOfASessionThatIsNotSaved: true, isTheMacLoggingOutOrShuttingDown: true),
                       .askingAboutTheReportThatIsNotSaved)
    }

    func testQuittingWithNoSessionAndNoReportNeedsNothing() {
        let refusal = LinkRefusal(reason: .missing, problems: [])
        for state in [SessionState.noInvitation, .invited(.example()), .gettingReady(.example()), .linkRefused(refusal, earlierInvitation: nil)] {
            XCTAssertEqual(whatQuittingNeedsFirst(in: state), .nothing, "\(state)")
            XCTAssertEqual(whatQuittingNeedsFirst(in: state, isTheMacLoggingOutOrShuttingDown: true), .nothing, "\(state)")
        }
    }
}
