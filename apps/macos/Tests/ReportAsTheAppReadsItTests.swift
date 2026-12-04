// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class ReportAsTheAppReadsItTests: XCTestCase {
    private func reportWithAUsageThisAppDoesNotKnow() throws -> Data {
        let report = try XCTUnwrap(String(data: SharedFixtures.format("report.json"), encoding: .utf8))
        let usage = try XCTUnwrap(report.range(of: #""usageAtTheEnd"\s*:\s*"[A-Za-z]+""#, options: .regularExpression))
        return Data(report.replacingCharacters(in: usage, with: #""usageAtTheEnd": "aUsageOfALaterCore""#).utf8)
    }

    func testAReportWithAValueThisAppDoesNotKnowIsStillHeldByteForByteAndShown() throws {
        let asTheCoreWroteIt = try reportWithAUsageThisAppDoesNotKnow()
        let concluded = try CoreSession.ConcludedSession(repliedBy: CoreCall.Reply(bytes: asTheCoreWroteIt))
        XCTAssertEqual(concluded.reportAsTheCoreWroteIt, asTheCoreWroteIt, "these are the bytes that are sealed and saved")
        XCTAssertThrowsError(try concluded.reportInFull(), "the app's full mirror of the report cannot read it")

        let whole = try JSONDecoder().decode(SessionReport.self, from: SharedFixtures.format("report.json"))
        XCTAssertEqual(concluded.report.invitation, whole.invitation)
        XCTAssertEqual(concluded.report.session, whole.session)
        XCTAssertEqual(concluded.report.notCovered, whole.notCovered)
    }

    func testARefusalIsNotMistakenForAReport() {
        XCTAssertThrowsError(try CoreSession.ConcludedSession(repliedBy: CoreCall.Reply(bytes: Data(#"{"error": "no session was begun"}"#.utf8)))) { error in
            guard case CoreCall.Failure.refused("no session was begun") = error else { return XCTFail("\(error)") }
        }
    }

    func testASecondIsObservedAndItsOriginsLearnedReadingOnlyWhatIsNotCoveredAndWhatIsAsked() throws {
        let session = CoreSession(writtenBy: .example)
        try session.begin(invitation: .example(), startedAt: Date(timeIntervalSince1970: 0), isRehearsal: false)
        var snapshot = SecondSnapshot(isNetworkVisible: false)
        snapshot.windows = [WindowFact(app: "Helper", width: 480, height: 320, isHiddenFromCapture: true)]
        var appsWhoseOriginWasAsked: [String] = []
        var notCovered: [BlindSpot] = []
        for _ in 0..<30 {
            notCovered = try session.whatIsNotCovered(after: session.show(snapshot, environment: .withNothingOutOfView())) { app in
                appsWhoseOriginWasAsked.append(app)
                return Origin(signature: .developer)
            }
        }
        XCTAssertEqual(notCovered.map(\.what), ["Network connections"])
        XCTAssertEqual(appsWhoseOriginWasAsked, ["Helper"], "asked once, when the rules wanted it")
        XCTAssertEqual(try session.learn([:]).originsWanted, [], "and learned")
        XCTAssertFalse(try session.learnTheOriginsWantedNow { _ in Origin() }, "nothing is left to ask")
        XCTAssertEqual(try session.conclude(endedAt: Date(timeIntervalSince1970: 30), endedBy: .candidate).report.session.secondsCovered, 30)
    }
}
