// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class SessionEndQuestionTests: XCTestCase {
    private final class ObservationThatObservesNothing: SessionObservation {
        func start() {}
        func stop() {}
        func origin(of app: String) -> Origin { Origin(signature: .developer) }
    }

    private final class CollectorThatCollectsNothing: Collector {
        func start() {}
        func stop() {}
    }

    private var directory: URL!
    private var engine: SessionEngine!
    private var question: SessionEndQuestion!

    override func setUpWithError() throws {
        directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        engine = SessionEngine(session: CoreSession(), observation: ObservationThatObservesNothing(),
                               networkCollection: CollectorThatCollectsNothing(), reports: ReportFiles(directory: directory),
                               heldInvitation: HeldInvitation(folder: directory), now: { Date(timeIntervalSince1970: 0) })
        question = SessionEndQuestion(engine: engine)
    }

    override func tearDownWithError() throws {
        question = nil
        engine = nil
        try? FileManager.default.removeItem(at: directory)
    }

    private func beginASession() throws {
        engine.receive(link: try XCTUnwrap(URL(string: Invitation.example().asLink())))
        engine.agree()
        engine.beginSession()
        XCTAssertTrue(engine.isSessionRunning, String(describing: engine.failure))
    }

    func testWithNoSessionRunningNothingIsAsked() {
        question.askToEndNow()
        XCTAssertNil(question.occasion)
    }

    func testKeepingTheSessionPutsTheQuestionAwayAndTheSessionGoesOn() throws {
        try beginASession()
        question.askToEndNow()
        XCTAssertEqual(question.occasion, .endingNow)
        question.keepTheSession()
        XCTAssertNil(question.occasion)
        XCTAssertTrue(engine.isSessionRunning)
    }

    func testEndingTheSessionEndsItWithAReport() throws {
        try beginASession()
        question.askToEndNow()
        question.endTheSession()
        XCTAssertNil(question.occasion)
        guard case .finished = engine.state else { return XCTFail("not finished: \(engine.state)") }
    }

    func testAQuitIsRefusedWhenTheCandidateKeepsTheSession() throws {
        try beginASession()
        var replies: [Bool] = []
        question.askToQuit { replies.append($0) }
        XCTAssertEqual(question.occasion, .quitting)
        question.keepTheSession()
        XCTAssertEqual(replies, [false])
        XCTAssertTrue(engine.isSessionRunning)
    }

    func testAQuitGoesAheadOnlyOnceTheSessionHasEnded() throws {
        try beginASession()
        var sessionWasRunningAtTheReply: [Bool] = []
        question.askToQuit { quits in
            XCTAssertTrue(quits)
            sessionWasRunningAtTheReply.append(self.engine.isSessionRunning)
        }
        question.endTheSession()
        XCTAssertEqual(sessionWasRunningAtTheReply, [false])
    }

    func testAnotherQuitRefusesTheOneStillWaiting() throws {
        try beginASession()
        var replies: [String] = []
        question.askToQuit { replies.append("first \($0)") }
        question.askToQuit { replies.append("second \($0)") }
        question.endTheSession()
        XCTAssertEqual(replies, ["first false", "second true"])
    }

    func testASessionThatEndsOnItsOwnWhileAQuitIsAskedRefusesTheQuitSoTheReportIsSeen() throws {
        try beginASession()
        var replies: [Bool] = []
        question.askToQuit { replies.append($0) }
        engine.endSession()
        question.withdrawTheQuestion()
        XCTAssertEqual(replies, [false])
        XCTAssertNil(question.occasion)
    }

    func testEndingFromThePanelWithNoQuestionAskedEndsTheSession() throws {
        try beginASession()
        question.endTheSession()
        guard case .finished = engine.state else { return XCTFail("not finished: \(engine.state)") }
    }
}
