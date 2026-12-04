// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class WorkMacOSMustNotNapThroughTests: XCTestCase {
    func testTheActivityIsBegunOnceAndEndedOnceHoweverOftenItIsAsked() {
        let observing = WorkMacOSMustNotNapThrough()
        XCTAssertFalse(observing.isUnderway)
        observing.begin(reason: "A test observes.")
        observing.begin(reason: "A test observes.")
        XCTAssertTrue(observing.isUnderway)
        observing.end()
        XCTAssertFalse(observing.isUnderway)
        observing.end()
        XCTAssertFalse(observing.isUnderway)
    }
}
