// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class HeldInvitationTests: XCTestCase {
    private final class ObservationThatObservesNothing: SessionObservation {
        func start() {}
        func stop() {}
        func origin(of app: String) -> Origin { Origin() }
    }

    private final class CollectorThatCollectsNothing: Collector {
        func start() {}
        func stop() {}
    }

    private var folder: URL!

    override func setUpWithError() throws {
        folder = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
    }

    override func tearDownWithError() throws {
        try? FileManager.default.removeItem(at: folder)
    }

    private func launch() -> SessionEngine {
        SessionEngine(session: CoreSession(), observation: ObservationThatObservesNothing(),
                      networkCollection: CollectorThatCollectsNothing(), reports: ReportFiles(directory: folder),
                      heldInvitation: HeldInvitation(folder: folder))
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
        XCTAssertEqual(launch().state, .noInvitation, "an invitation is used once")
    }

    func testAHeldFileThatIsNotAnInvitationIsNotHeld() throws {
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        try Data("{\"title\": \"not an invitation\"}".utf8).write(to: folder.appendingPathComponent("Held invitation.json"))
        XCTAssertEqual(launch().state, .noInvitation)
    }
}
