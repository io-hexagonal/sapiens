// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class ProviderAnswersTests: XCTestCase {
    private let start = Date(timeIntervalSince1970: 1_000)
    private let interval = ProviderAnswers.secondsBeforeAProviderThatWasNotAPartIsAskedAboutAgain

    func testAProviderFoundToBeAPartOfTheOperatingSystemIsNeverAskedAboutAgain() {
        var answers = ProviderAnswers()
        var timesAsked = 0
        for second in [0, 1, interval, interval * 10] {
            let isPart = answers.isPartOfTheOperatingSystem("com.apple.camera", now: start.addingTimeInterval(second)) {
                timesAsked += 1
                return true
            }
            XCTAssertTrue(isPart)
        }
        XCTAssertEqual(timesAsked, 1)
    }

    func testAProviderThatWasNotFoundIsAskedAboutAgainAfterAWhileSoAProviderThatStartedLateIsNotLeftOutForGood() {
        var answers = ProviderAnswers()
        var timesAsked = 0
        var isRunning = false
        func isPart(after seconds: TimeInterval) -> Bool {
            answers.isPartOfTheOperatingSystem("com.apple.camera", now: start.addingTimeInterval(seconds)) {
                timesAsked += 1
                return isRunning
            }
        }
        XCTAssertFalse(isPart(after: 0))
        isRunning = true
        XCTAssertFalse(isPart(after: interval - 1), "the answer is kept for a while, so not every reading lists the running programs")
        XCTAssertEqual(timesAsked, 1)
        XCTAssertTrue(isPart(after: interval))
        XCTAssertEqual(timesAsked, 2)
        isRunning = false
        XCTAssertTrue(isPart(after: interval * 3))
        XCTAssertEqual(timesAsked, 2)
    }

    func testEachProviderHasItsOwnAnswer() {
        var answers = ProviderAnswers()
        XCTAssertTrue(answers.isPartOfTheOperatingSystem("com.apple.camera", now: start) { true })
        XCTAssertFalse(answers.isPartOfTheOperatingSystem("com.example.camera", now: start) { false })
        XCTAssertTrue(answers.isPartOfTheOperatingSystem("com.apple.camera", now: start) { false })
    }
}
