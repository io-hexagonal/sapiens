// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class ReasonToAskBeforeStartingTests: XCTestCase {
    private let scheduledStart = Date(timeIntervalSince1970: 1_796_378_400)

    private func reason(level: ObservationLevel = .full, minutesFromTheStart minutes: Double = 0,
                        _ networkObserver: NetworkObserverState = .on) -> ReasonToAskBeforeStarting? {
        ReasonToAskBeforeStarting.aSession(of: .example(minutes: 45, level: level), at: scheduledStart.addingTimeInterval(minutes * 60),
                                           networkObserver: networkObserver)
    }

    func testTheExampleStartsWhenTheseTestsSayItDoes() {
        XCTAssertEqual(Invitation.example().startsAtDate, scheduledStart)
    }

    func testStartingIsAskedAboutOnlyMoreThanAnHourBeforeTheSchedule() {
        XCTAssertEqual(reason(minutesFromTheStart: -61), .theInterviewIsFarAhead)
        XCTAssertEqual(reason(minutesFromTheStart: -24 * 60), .theInterviewIsFarAhead)
        XCTAssertNil(reason(minutesFromTheStart: -60))
        XCTAssertNil(reason(minutesFromTheStart: 0))
        XCTAssertNil(reason(minutesFromTheStart: 3 * 60))
    }

    func testAtTheFullLevelAnObserverThatWaitsForTheCandidateIsAReasonAndAtTheStandardLevelItIsNone() {
        XCTAssertEqual(reason(.awaitingApproval), .theNetworkObserverIsNotOn)
        XCTAssertEqual(reason(.notSetUp), .theNetworkObserverIsNotOn)
        XCTAssertNil(reason(level: .standard, .awaitingApproval))
        XCTAssertNil(reason(.checking), "an observer still being checked does not wait for the candidate")
    }

    func testBothReasonsAreOneAnswer() {
        XCTAssertEqual(reason(minutesFromTheStart: -24 * 60, .awaitingApproval), .theInterviewIsFarAheadAndTheNetworkObserverIsNotOn)
        XCTAssertEqual(reason(level: .standard, minutesFromTheStart: -24 * 60, .awaitingApproval), .theInterviewIsFarAhead)
    }
}
