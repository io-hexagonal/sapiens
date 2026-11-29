// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class MenuBarGlyphStateTests: XCTestCase {
    private let network = BlindSpot(what: "Network connections", detail: "Not observed at the Standard level.")
    private let display = BlindSpot(what: "A second display", detail: "Connected. What it shows cannot be known.")

    private func glyph(firstSecond: [BlindSpot]?, now: [BlindSpot], isSessionRunning: Bool = true) -> MenuBarGlyphState {
        MenuBarGlyphState(coverage: LiveCoverage(notCovered: now, notCoveredInTheFirstSecond: firstSecond), isSessionRunning: isSessionRunning)
    }

    func testWithNoSessionTheGlyphIsIdle() {
        XCTAssertEqual(glyph(firstSecond: [], now: [display], isSessionRunning: false), .noSession)
    }

    func testWhatWasNotCoveredFromTheFirstSecondDoesNotNeedTheCandidate() {
        XCTAssertEqual(glyph(firstSecond: [network], now: [BlindSpot(what: "Network connections", detail: "Changed detail.")]),
                       .sessionRunning)
        XCTAssertEqual(glyph(firstSecond: nil, now: [network]), .sessionRunning, "before the first second is known, nothing is new")
    }

    func testADisplayPluggedInAfterTheFirstSecondNeedsTheCandidate() {
        XCTAssertEqual(glyph(firstSecond: [network], now: [network, display]), .needsYou)
    }
}
