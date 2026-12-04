// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class SecondsNotObservedTests: XCTestCase {
    func testSecondsObservedOneAfterTheOtherLeaveNoneBetweenThemHoweverTheTimerDrifts() {
        var notObserved = SecondsNotObserved()
        XCTAssertEqual(notObserved.before(aSecondObservedAtSecondsOnTheClock: 500), 0, "nothing was observed before, so there is no gap to state")
        notObserved.aSecondWasObserved(atSecondsOnTheClock: 100)
        for secondsOnTheClock in [101, 101.9, 103.1, 104.49] {
            XCTAssertEqual(notObserved.before(aSecondObservedAtSecondsOnTheClock: secondsOnTheClock), 0, "\(secondsOnTheClock)")
            notObserved.aSecondWasObserved(atSecondsOnTheClock: secondsOnTheClock)
        }
    }

    func testATimerHalfASecondLateOrMoreFollowedByOneOnTimeStatesNothing() {
        var notObserved = SecondsNotObserved()
        notObserved.aSecondWasObserved(atSecondsOnTheClock: 100)
        for secondsOnTheClock in [101.5, 102, 103.9, 104] {
            XCTAssertEqual(notObserved.before(aSecondObservedAtSecondsOnTheClock: secondsOnTheClock), 0, "\(secondsOnTheClock)")
            notObserved.aSecondWasObserved(atSecondsOnTheClock: secondsOnTheClock)
        }
    }

    func testLatenessThatAddsUpToAWholeSecondIsOneSecondNotObserved() {
        var notObserved = SecondsNotObserved()
        notObserved.aSecondWasObserved(atSecondsOnTheClock: 100)
        XCTAssertEqual(notObserved.before(aSecondObservedAtSecondsOnTheClock: 101.5), 0)
        notObserved.aSecondWasObserved(atSecondsOnTheClock: 101.5)
        XCTAssertEqual(notObserved.before(aSecondObservedAtSecondsOnTheClock: 103), 1, "two seconds observed in three")
        notObserved.aSecondWasObserved(atSecondsOnTheClock: 103)
        XCTAssertEqual(notObserved.before(aSecondObservedAtSecondsOnTheClock: 104), 0)
    }

    func testTimersCloserThanASecondStateNothingAndDoNotHideALaterGap() {
        var notObserved = SecondsNotObserved()
        notObserved.aSecondWasObserved(atSecondsOnTheClock: 10)
        for secondsOnTheClock in [10.3, 10.6, 11] {
            XCTAssertEqual(notObserved.before(aSecondObservedAtSecondsOnTheClock: secondsOnTheClock), 0, "\(secondsOnTheClock)")
            notObserved.aSecondWasObserved(atSecondsOnTheClock: secondsOnTheClock)
        }
        XCTAssertEqual(notObserved.before(aSecondObservedAtSecondsOnTheClock: 14), 2)
    }

    func testTheSecondsATimerDidNotFireForAreCountedOnceBeforeTheSecondThatFollowsThem() {
        var notObserved = SecondsNotObserved()
        notObserved.aSecondWasObserved(atSecondsOnTheClock: 100)
        XCTAssertEqual(notObserved.before(aSecondObservedAtSecondsOnTheClock: 102), 1, "one second went by with no observation")
        XCTAssertEqual(notObserved.before(aSecondObservedAtSecondsOnTheClock: 166), 65, "the Mac slept for a minute")
        notObserved.aSecondWasObserved(atSecondsOnTheClock: 166)
        XCTAssertEqual(notObserved.before(aSecondObservedAtSecondsOnTheClock: 167), 0, "a gap is stated once")
    }

    func testASecondTheCoreWasNotShownCountsAsNotObserved() {
        var notObserved = SecondsNotObserved()
        notObserved.aSecondWasObserved(atSecondsOnTheClock: 100)
        XCTAssertEqual(notObserved.before(aSecondObservedAtSecondsOnTheClock: 101), 0)
        XCTAssertEqual(notObserved.before(aSecondObservedAtSecondsOnTheClock: 102), 1, "the second at 101 was never recorded as observed")
    }

    func testAGapLongerThanTheCountCanHoldIsTheLargestCount() {
        var notObserved = SecondsNotObserved()
        notObserved.aSecondWasObserved(atSecondsOnTheClock: 0)
        XCTAssertEqual(notObserved.before(aSecondObservedAtSecondsOnTheClock: .greatestFiniteMagnitude), .max)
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
