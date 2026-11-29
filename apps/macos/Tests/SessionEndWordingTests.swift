// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class SessionEndWordingTests: XCTestCase {
    func testEndingNowAsksAndQuittingSaysWhatItEnds() {
        let endingNow = SessionEndWording(occasion: .endingNow)
        XCTAssertEqual(endingNow.question, "End the session now?")
        XCTAssertEqual(endingNow.end, "End session")
        XCTAssertEqual(endingNow.keep, "Keep the session")

        let quitting = SessionEndWording(occasion: .quitting)
        XCTAssertEqual(quitting.question, "Quitting ends the session")
        XCTAssertEqual(quitting.end, "End session and quit")
        XCTAssertEqual(quitting.keep, "Keep the session")
    }
}
