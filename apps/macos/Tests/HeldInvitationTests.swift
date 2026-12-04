// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class HeldInvitationTests: XCTestCase {
    private var folder: URL!

    override func setUpWithError() throws {
        folder = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
    }

    override func tearDownWithError() throws {
        try? FileManager.default.removeItem(at: folder)
    }

    private static let start = Date(timeIntervalSince1970: 36_120)

    private func launch(session: CoreSession = CoreSession(writtenBy: .example)) -> SessionEngine {
        SessionEngine(session: session, observation: ObservationThatObservesNothing(), reports: ReportFiles(folder: folder),
                      heldInvitation: HeldInvitation(folder: folder), now: { Self.start })
    }

    private func agree(to invitation: Invitation, in engine: SessionEngine) throws {
        engine.receive(link: try XCTUnwrap(URL(string: invitation.asLink())))
        engine.agree()
    }

    func testNothingIsHeldUntilAnInvitationIsHeld() {
        XCTAssertNil(HeldInvitation(folder: folder).read())
    }

    func testAnInvitationHeldIsReadBackAsItWasAndIsGoneOnceReleased() {
        let held = HeldInvitation(folder: folder)
        held.hold(.example(level: .full, logo: "data:image/png;base64,iVBORw0KGgo="))
        XCTAssertEqual(HeldInvitation(folder: folder).read(), .example(level: .full, logo: "data:image/png;base64,iVBORw0KGgo="))
        held.release()
        XCTAssertNil(held.read())
    }

    func testAgreeingHoldsTheInvitationAcrossALaunch() throws {
        try agree(to: .example(), in: launch())
        XCTAssertEqual(launch().state, .gettingReady(.example()))
    }

    func testAnInvitationOnlyLookedAtIsNotHeld() throws {
        launch().receive(link: try XCTUnwrap(URL(string: Invitation.example().asLink())))
        XCTAssertEqual(launch().state, .noInvitation)
    }

    func testDecliningReleasesTheHold() throws {
        let engine = launch()
        try agree(to: .example(), in: engine)
        engine.decline()
        XCTAssertEqual(launch().state, .noInvitation)
    }

    func testARehearsalKeepsTheHoldAndARealSessionReleasesIt() throws {
        let engine = launch()
        try agree(to: .example(), in: engine)
        engine.beginRehearsal()
        engine.endSession()
        XCTAssertEqual(launch().state, .gettingReady(.example()), "a rehearsal does not use the invitation")

        engine.leaveReport()
        engine.beginSession()
        engine.endSession()
        guard case .finished = engine.state else { return XCTFail("\(engine.state), \(String(describing: engine.failure))") }
        XCTAssertEqual(launch().state, .noInvitation, "the invitation is let go once its session has a report; its link opens it again")
    }

    func testAHeldInvitationWhoseReportKeyIsNoPointOnTheCurveIsLetGoAtLaunchSoNoSessionEndsWithAReportThatCannotBeSealed() {
        let offTheCurve = (Data([4]) + Data(repeating: 1, count: 64)).base64url
        HeldInvitation(folder: folder).hold(.example(reportKey: offTheCurve))
        XCTAssertEqual(launch().state, .noInvitation)
        XCTAssertNil(HeldInvitation(folder: folder).read(), "the file is let go, so the next launch does not read it again")
    }

    func testASessionCutOffBeforeItEndedIsToldOnceAtTheNextLaunch() throws {
        let cutOff = launch()
        try agree(to: .example(), in: cutOff)
        cutOff.beginSession()
        XCTAssertTrue(cutOff.isSessionRunning)

        let next = launch()
        XCTAssertEqual(next.state, .gettingReady(.example()), "the invitation can still be used")
        XCTAssertEqual(next.failure, .sessionEndedWithoutReport(reason: FailureWording.reasonOfASessionCutOff(startedAt: Self.start)))
        XCTAssertNil(launch().failure, "it is told once")
    }

    func testASessionThatEndedLeavesNothingToTellAtTheNextLaunchWithOrWithoutAReport() throws {
        let withAReport = launch()
        try agree(to: .example(), in: withAReport)
        withAReport.beginSession()
        withAReport.endSession()
        XCTAssertNil(launch().failure)

        let session = CoreSession(writtenBy: .example)
        let withoutAReport = launch(session: session)
        try agree(to: .example(), in: withoutAReport)
        withoutAReport.beginSession()
        _ = try session.conclude(endedAt: Self.start, endedBy: .candidate)
        withoutAReport.endSession()
        guard case .sessionEndedWithoutReport = withoutAReport.failure else { return XCTFail("\(String(describing: withoutAReport.failure))") }
        let next = launch()
        XCTAssertEqual(next.state, .gettingReady(.example()))
        XCTAssertNil(next.failure, "the candidate was told when it ended")
    }

    func testAHeldFileThatIsNotAnInvitationIsNotHeld() throws {
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        try Data("{\"title\": \"not an invitation\"}".utf8).write(to: folder.appendingPathComponent("Held invitation.json"))
        XCTAssertEqual(launch().state, .noInvitation)
    }
}
