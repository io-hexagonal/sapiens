// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class SessionStartWordingTests: XCTestCase {
    private let britain = Locale(identifier: "en_GB")
    private let utc = TimeZone(identifier: "UTC") ?? .gmt
    private let scheduledStart = Date(timeIntervalSince1970: 1_796_378_400)

    private func wording(minutesFromTheStart minutes: Double) -> SessionStartWording {
        SessionStartWording(invitation: .example(minutes: 45), now: scheduledStart.addingTimeInterval(minutes * 60),
                            locale: britain, timeZone: utc)
    }

    func testTheExampleStartsWhenTheseTestsSayItDoes() {
        XCTAssertEqual(Invitation.example().startsAtDate, scheduledStart)
    }

    func testNearTheTimeOnlyTheLengthIsSaid() {
        for minutes: Double in [-60, -5, 0, 30, 60] {
            XCTAssertEqual(wording(minutesFromTheStart: minutes).howLongItCanRun,
                           "The session can run for 45 minutes. You can end it at any time.", "\(minutes)")
        }
    }

    func testMoreThanAnHourBeforeOrAfterTheScheduleIsSaidFirst() {
        for minutes: Double in [-61, -24 * 60, 61, 3 * 60] {
            XCTAssertEqual(wording(minutesFromTheStart: minutes).howLongItCanRun,
                           "Scheduled for Friday 4 December, 10:00. The session can run for 45 minutes. You can end it at any time.",
                           "\(minutes)")
        }
    }

    func testStartingIsConfirmedOnlyMoreThanAnHourBeforeTheSchedule() {
        XCTAssertTrue(wording(minutesFromTheStart: -61).asksBeforeStarting)
        XCTAssertTrue(wording(minutesFromTheStart: -24 * 60).asksBeforeStarting)
        XCTAssertFalse(wording(minutesFromTheStart: -60).asksBeforeStarting)
        XCTAssertFalse(wording(minutesFromTheStart: 0).asksBeforeStarting)
        XCTAssertFalse(wording(minutesFromTheStart: 3 * 60).asksBeforeStarting)
    }

    func testTheConfirmationSaysWhenTheInterviewIsInLocalTimeAndWhatStartingNowCosts() {
        XCTAssertEqual(wording(minutesFromTheStart: -24 * 60).whatToWeighBeforeStarting,
                       "It is on Friday 4 December at 10:00, your time. An invitation can be used once. If you start now, there will be no session left for the interview.")
    }

    func testTheQuestionSaysHowFarAheadTheInterviewIs() {
        XCTAssertEqual(wording(minutesFromTheStart: -3 * 60).questionBeforeStartingEarly, "The interview starts in 3 hours")
        XCTAssertEqual(wording(minutesFromTheStart: -24 * 60).questionBeforeStartingEarly, "The interview starts tomorrow")
    }
}
