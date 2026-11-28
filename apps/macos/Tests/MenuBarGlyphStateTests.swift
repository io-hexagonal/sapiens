// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class MenuBarGlyphStateTests: XCTestCase {
    private let network = BlindSpot(what: "Network connections", detail: "Not observed at the Standard level.")
    private let display = BlindSpot(what: "A second display", detail: "Connected. What it shows cannot be known.")

    func testWithNoSessionTheGlyphIsIdle() {
        XCTAssertEqual(MenuBarGlyphState(notCoveredInTheFirstSecond: [], notCoveredNow: [display], isSessionRunning: false), .noSession)
    }

    func testWhatWasNotCoveredFromTheFirstSecondDoesNotNeedTheCandidate() {
        let state = MenuBarGlyphState(notCoveredInTheFirstSecond: [network],
                                      notCoveredNow: [BlindSpot(what: "Network connections", detail: "Changed detail.")],
                                      isSessionRunning: true)
        XCTAssertEqual(state, .sessionRunning)
        XCTAssertEqual(MenuBarGlyphState(notCoveredInTheFirstSecond: nil, notCoveredNow: [network], isSessionRunning: true),
                       .sessionRunning, "before the first second is known, nothing is new")
    }

    func testADisplayPluggedInAfterTheFirstSecondNeedsTheCandidate() {
        XCTAssertEqual(MenuBarGlyphState(notCoveredInTheFirstSecond: [network], notCoveredNow: [network, display], isSessionRunning: true),
                       .needsYou)
    }
}
