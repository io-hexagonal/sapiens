// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class QuittingTests: XCTestCase {
    private var directory: URL!
    private var engine: SessionEngine!
    private var sessionEndAsking: SessionEndAsking!
    private var reportNotSavedAsking: ReportNotSavedAsking!
    private var quitting: Quitting!
    private var timesTheWindowCameForward = 0
    private var replies: [Bool] = []

    override func setUpWithError() throws {
        directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
    }

    override func tearDownWithError() throws {
        quitting = nil
        sessionEndAsking = nil
        reportNotSavedAsking = nil
        engine = nil
        try? FileManager.default.removeItem(at: directory)
    }

    private func beginASession(withReportsSaved canBeSaved: Bool) throws {
        let reports = directory.appendingPathComponent("Reports", isDirectory: true)
        if !canBeSaved { try Data().write(to: reports) }
        engine = SessionEngine(session: CoreSession(writtenBy: .example), observation: ObservationThatObservesNothing(),
                               reports: ReportFiles(folder: reports), heldInvitation: HeldInvitation(folder: directory),
                               now: { Date(timeIntervalSince1970: 0) })
        sessionEndAsking = SessionEndAsking(engine: engine)
        reportNotSavedAsking = ReportNotSavedAsking(engine: engine)
        quitting = Quitting(engine: engine, sessionEndAsking: sessionEndAsking, reportNotSavedAsking: reportNotSavedAsking,
                            bringTheWindowForward: { [unowned self] in timesTheWindowCameForward += 1 })
        engine.receive(link: try XCTUnwrap(URL(string: Invitation.example().asLink())))
        engine.agree()
        engine.beginSession()
        XCTAssertTrue(engine.isSessionRunning, String(describing: engine.failure))
    }

    private func quit(isTheMacLoggingOutOrShuttingDown: Bool = false) -> Quitting.Reply {
        quitting.reply(isTheMacLoggingOutOrShuttingDown: isTheMacLoggingOutOrShuttingDown) { [unowned self] in replies.append($0) }
    }

    func testEndingTheSessionToQuitQuitsOnceItsReportIsSaved() throws {
        try beginASession(withReportsSaved: true)
        XCTAssertEqual(quit(), .later)
        XCTAssertEqual(sessionEndAsking.occasion, .quitting)
        XCTAssertEqual(timesTheWindowCameForward, 1)

        sessionEndAsking.endTheSession()
        XCTAssertEqual(replies, [true])
        guard case .finished = engine.state else { return XCTFail("not finished: \(engine.state)") }
        XCTAssertFalse(reportNotSavedAsking.isAsked)
    }

    func testEndingTheSessionToQuitAsksAboutAReportThatCouldNotBeSavedBeforeQuitting() throws {
        try beginASession(withReportsSaved: false)
        XCTAssertEqual(quit(), .later)
        sessionEndAsking.endTheSession()
        XCTAssertEqual(replies, [], "Sapiens holds the only copy of the report, so the quit waits")
        XCTAssertTrue(reportNotSavedAsking.isAsked)
        XCTAssertEqual(timesTheWindowCameForward, 2)

        reportNotSavedAsking.quitWithoutTheReport()
        XCTAssertEqual(replies, [true])
    }

    func testKeepingTheSessionRefusesTheQuit() throws {
        try beginASession(withReportsSaved: true)
        XCTAssertEqual(quit(), .later)
        sessionEndAsking.keepTheSession()
        XCTAssertEqual(replies, [false])
        XCTAssertTrue(engine.isSessionRunning)
    }

    func testLoggingOutEndsTheSessionWithoutAskingAndQuitsOnceItsReportIsSaved() throws {
        try beginASession(withReportsSaved: true)
        XCTAssertEqual(quit(isTheMacLoggingOutOrShuttingDown: true), .now)
        guard case .finished = engine.state else { return XCTFail("not finished: \(engine.state)") }
        XCTAssertNil(sessionEndAsking.occasion)
        XCTAssertEqual(timesTheWindowCameForward, 0)
    }

    func testLoggingOutAsksAboutAReportThatCouldNotBeSaved() throws {
        try beginASession(withReportsSaved: false)
        XCTAssertEqual(quit(isTheMacLoggingOutOrShuttingDown: true), .later)
        XCTAssertNil(sessionEndAsking.occasion)
        XCTAssertTrue(reportNotSavedAsking.isAsked)
        reportNotSavedAsking.keepSapiensOpen()
        XCTAssertEqual(replies, [false])
    }

    func testAQuitThatWasRefusedLeavesNothingBehindSoALogOutAfterItEndsTheSessionWithoutAsking() throws {
        try beginASession(withReportsSaved: true)
        XCTAssertEqual(quit(), .later)
        sessionEndAsking.keepTheSession()
        XCTAssertEqual(quit(isTheMacLoggingOutOrShuttingDown: true), .now)
        XCTAssertEqual(replies, [false])
        XCTAssertNil(sessionEndAsking.occasion)
        guard case .finished = engine.state else { return XCTFail("not finished: \(engine.state)") }
    }
}
