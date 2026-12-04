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

    func testTheConfirmationSaysWhenTheInterviewIsInLocalTimeAndWhatStartingNowCosts() {
        XCTAssertEqual(wording(minutesFromTheStart: -24 * 60).whatToWeighBeforeStarting,
                       "It is on Friday 4 December at 10:00, your time. A session you start now will have ended before the interview. "
                           + "For the interview you would open the invitation link again and start another.")
    }

    func testTheQuestionSaysHowFarAheadTheInterviewIs() {
        XCTAssertEqual(wording(minutesFromTheStart: -3 * 60).questionBeforeStartingEarly, "The interview starts in 3 hours")
        XCTAssertEqual(wording(minutesFromTheStart: -24 * 60).questionBeforeStartingEarly, "The interview starts tomorrow")
    }

    func testOnlyAtTheFullLevelAnObserverThatWaitsForTheCandidateIsSaidToBeSomethingToStartWithout() {
        let full = SessionStartWording(invitation: .example(level: .full), now: scheduledStart)
        XCTAssertEqual(full.whatCanStartWithout(networkObserver: .notSetUp), "You can also start the session without the network observer.")
        XCTAssertNil(full.whatCanStartWithout(networkObserver: .on))
        XCTAssertNil(full.whatCanStartWithout(networkObserver: .checking))
        XCTAssertNil(SessionStartWording(invitation: .example(level: .standard), now: scheduledStart).whatCanStartWithout(networkObserver: .notSetUp))
    }
}
