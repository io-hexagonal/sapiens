// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class LiveCoverageTests: XCTestCase {
    private let network = BlindSpot(what: "Network connections", detail: "The network observer is not on.")
    private let display = BlindSpot(what: "A second display", detail: "2 displays are connected.")

    func testTheFirstSecondRecordedFixesWhatWasNotCoveredFromTheStart() {
        var coverage = LiveCoverage()
        XCTAssertFalse(coverage.hasObservedItsFirstSecond)

        coverage.record(notCoveredThisSecond: [network])
        coverage.record(notCoveredThisSecond: [network, display])

        XCTAssertTrue(coverage.hasObservedItsFirstSecond)
        XCTAssertEqual(coverage.notCoveredInTheFirstSecond, [network])
        XCTAssertEqual(coverage.notCovered, [network, display])
        XCTAssertEqual(coverage.notCoveredSinceTheFirstSecond, [display])
    }

    func testForgettingTheFirstSecondLetsTheNextSecondRecordedBeTheFirst() {
        var coverage = LiveCoverage()
        coverage.record(notCoveredThisSecond: [network])
        coverage.forgetTheFirstSecond()
        XCTAssertFalse(coverage.hasObservedItsFirstSecond)

        coverage.record(notCoveredThisSecond: [display])
        XCTAssertEqual(coverage.notCoveredInTheFirstSecond, [display])
    }

    func testForgettingWhatIsNotCoveredNowKeepsTheFirstSecond() {
        var coverage = LiveCoverage()
        coverage.record(notCoveredThisSecond: [network])
        coverage.forgetWhatIsNotCoveredNow()

        XCTAssertEqual(coverage.notCovered, [])
        XCTAssertEqual(coverage.notCoveredInTheFirstSecond, [network])
    }
}
