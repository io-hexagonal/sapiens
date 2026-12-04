// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class ReportNotSavedAskingTests: XCTestCase {
    private var directory: URL!
    private var engine: SessionEngine!
    private var question: ReportNotSavedAsking!

    override func setUpWithError() throws {
        directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        let fileWhereTheFolderShouldBe = directory.appendingPathComponent("occupied")
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        try Data().write(to: fileWhereTheFolderShouldBe)
        engine = SessionEngine(session: CoreSession(writtenBy: .example), observation: ObservationThatObservesNothing(),
                               reports: ReportFiles(folder: fileWhereTheFolderShouldBe), heldInvitation: HeldInvitation(folder: directory),
                               now: { Date(timeIntervalSince1970: 0) })
        question = ReportNotSavedAsking(engine: engine)
        engine.receive(link: try XCTUnwrap(URL(string: Invitation.example().asLink())))
        engine.agree()
        engine.beginSession()
        XCTAssertTrue(engine.isSessionRunning, String(describing: engine.failure))
    }

    override func tearDownWithError() throws {
        question = nil
        engine = nil
        try? FileManager.default.removeItem(at: directory)
    }

    func testAQuitWithTheReportNotSavedGoesAheadOnceItIsSavedElsewhere() throws {
        engine.endSession()
        var replies: [Bool] = []
        question.askToQuit { replies.append($0) }
        XCTAssertTrue(question.isAsked)

        question.saveItElsewhere { _, _ in nil }
        XCTAssertEqual(replies, [], "no place was chosen, so the question stays")
        XCTAssertTrue(question.isAsked)

        let elsewhere = directory.appendingPathComponent("A copy.sapiens")
        question.saveItElsewhere { suggestedName, isSealed in
            XCTAssertEqual(suggestedName, "Senior engineer interview 1970-01-01.sapiens")
            XCTAssertTrue(isSealed)
            return elsewhere
        }
        XCTAssertEqual(replies, [true])
        XCTAssertFalse(question.isAsked)
        XCTAssertEqual(try Data(contentsOf: elsewhere).prefix(7), Data("SAPIENS".utf8), "what was saved is the sealed report")
    }

    func testAQuitWithTheReportNotSavedGoesAheadWhenTheCandidateSaysToQuitWithoutIt() {
        engine.endSession()
        var replies: [Bool] = []
        question.askToQuit { replies.append($0) }
        question.quitWithoutTheReport()
        XCTAssertEqual(replies, [true])
        XCTAssertFalse(question.isAsked)
    }

    func testKeepingSapiensOpenRefusesTheQuitAndAnotherQuitRefusesTheOneStillWaiting() {
        engine.endSession()
        var replies: [String] = []
        question.askToQuit { replies.append("first \($0)") }
        question.askToQuit { replies.append("second \($0)") }
        question.keepSapiensOpen()
        XCTAssertEqual(replies, ["first false", "second false"])
        XCTAssertFalse(question.isAsked)
        question.keepSapiensOpen()
        XCTAssertEqual(replies.count, 2, "a question put away answers nothing more")
    }

    func testTheQuestionSaysWhatIsLostAndWhoWouldNotGetIt() {
        let wording = ReportNotSavedWording(invitation: .example())
        XCTAssertEqual(wording.question, "Quitting loses the report")
        XCTAssertEqual(wording.whatIsLost, "The report of this session is not saved anywhere yet, and Sapiens holds the only copy. "
                           + "\(Invitation.example().interviewer) cannot be sent it afterwards.")
        XCTAssertEqual(ReportNotSavedWording(invitation: nil).whatIsLost,
                       "The report of this session is not saved anywhere yet, and Sapiens holds the only copy.")
    }
}
