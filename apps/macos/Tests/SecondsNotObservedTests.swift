// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class SecondsNotObservedTests: XCTestCase {
    private struct SharedCase: Decodable {
        let `case`: String
        let beganAtMilliseconds: UInt64
        let ticksAtMilliseconds: [UInt64]
        let ticksNotShown: [Int]
        let stated: [UInt32]
    }

    private static func seconds(_ milliseconds: UInt64) -> TimeInterval {
        TimeInterval(milliseconds) / 1000
    }

    func testEverySharedCaseStatesWhatItSaysAsTheCoreDoes() throws {
        let cases = try JSONDecoder().decode([SharedCase].self, from: SharedFixtures.format("seconds-not-observed.json"))
        XCTAssertFalse(cases.isEmpty)
        for sharedCase in cases {
            var notObserved = SecondsNotObserved(sinceObservingBeganAtSecondsOnTheClock: Self.seconds(sharedCase.beganAtMilliseconds))
            let stated = sharedCase.ticksAtMilliseconds.enumerated().map { tick, at in
                let beforeIt = notObserved.beforeASecondObserved(atSecondsOnTheClock: Self.seconds(at))
                if sharedCase.ticksNotShown.contains(tick) { notObserved.theSecondWasNotShown(secondsNotObservedBeforeIt: beforeIt) }
                return beforeIt
            }
            XCTAssertEqual(stated, sharedCase.stated, sharedCase.case)
        }
    }

    func testAGapLongerThanTheCountCanHoldIsTheLargestCount() {
        var notObserved = SecondsNotObserved(sinceObservingBeganAtSecondsOnTheClock: 0)
        XCTAssertEqual(notObserved.beforeASecondObserved(atSecondsOnTheClock: 1), 0)
        XCTAssertEqual(notObserved.beforeASecondObserved(atSecondsOnTheClock: .greatestFiniteMagnitude), .max)
    }

    func testTheCoreStatesTheSecondsNotObservedInTheSecondAfterThemAndInTheReport() throws {
        let session = CoreSession(writtenBy: .example)
        try session.begin(invitation: .example(), startedAt: Date(timeIntervalSince1970: 0), isRehearsal: false)
        var afterAGap = SecondSnapshot.quietWithTheNetworkInView()
        afterAGap.secondsNotObservedBeforeThisOne = 65
        XCTAssertEqual(try session.observe(afterAGap, environment: .withNothingOutOfView()).notCovered.map(\.what), ["Time not observed"])
        XCTAssertEqual(try session.observe(.quietWithTheNetworkInView(), environment: .withNothingOutOfView()).notCovered, [])

        let report = try session.conclude(endedAt: Date(timeIntervalSince1970: 67), endedBy: .candidate).report
        XCTAssertEqual(report.session.secondsCovered, 2, "only the seconds observed are covered")
        let stated = try XCTUnwrap(report.notCovered.first { $0.what == "Time not observed" })
        XCTAssertTrue(stated.detail.contains("1m 05s"), stated.detail)
    }
}
