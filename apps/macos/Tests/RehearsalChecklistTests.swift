// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class RehearsalChecklistTests: XCTestCase {
    private let startedAt = Date(timeIntervalSince1970: 1_796_378_520)
    private let display = BlindSpot(what: "A second display", detail: "Connected. What it shows cannot be known.")

    private func rows(after seconds: TimeInterval, _ coverage: LiveCoverage) -> [RehearsalChecklist.Row] {
        RehearsalChecklist.rows(startedAt: startedAt, now: startedAt + seconds, coverage: coverage,
                                locale: Locale(identifier: "en_GB"), timeZone: TimeZone(identifier: "UTC")!)
    }

    private func observed(_ notCovered: [BlindSpot]) -> LiveCoverage {
        LiveCoverage(notCovered: notCovered, notCoveredInTheFirstSecond: notCovered)
    }

    func testBeforeTheFirstSecondItSaysTheRehearsalStartedAndIsStillChecking() {
        XCTAssertEqual(rows(after: 0, LiveCoverage()), [
            .init(mark: .done, subject: "The rehearsal started", reason: "At 10:02.", state: "Done"),
            .init(mark: .toDo, subject: "Sapiens observes this Mac", reason: "Reading its first second.", state: "Checking"),
            .init(mark: .toDo, subject: "What it would not cover", reason: "Known after the first second.", state: "Checking"),
        ])
    }

    func testOnceObservingItSaysEverythingIsCoveredWhenNothingWouldBeNoted() {
        XCTAssertEqual(rows(after: 185, observed([])), [
            .init(mark: .done, subject: "The rehearsal started", reason: "At 10:02.", state: "Done"),
            .init(mark: .done, subject: "Sapiens observes this Mac", reason: "Once a second, for 3 minutes so far.", state: "Working"),
            .init(mark: .done, subject: "Everything is covered", reason: "Nothing on this Mac would be noted as not covered.", state: "Fine"),
        ])
    }

    func testWhatIsNotCoveredIsListedInTheCoresWordsAsWhatWouldBeNoted() {
        XCTAssertEqual(rows(after: 185, observed([display])).last,
                       .init(mark: .notCovered, subject: "A second display", reason: "Connected. What it shows cannot be known.",
                             state: "Would be noted"))
    }

    func testHowLongItHasObservedCountsWholeMinutesAndNeverSeconds() {
        let reason = { (seconds: TimeInterval) in self.rows(after: seconds, self.observed([]))[1].reason }
        XCTAssertEqual(reason(59), "Once a second, for less than a minute so far.")
        XCTAssertEqual(reason(60), "Once a second, for 1 minute so far.")
        XCTAssertEqual(reason(119), "Once a second, for 1 minute so far.")
        XCTAssertEqual(reason(120), "Once a second, for 2 minutes so far.")
    }
}
