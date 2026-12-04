// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class ObservationMacOSMustNotNapThroughTests: XCTestCase {
    func testTheActivityThatKeepsMacOSFromNappingIsHeldFromTheStartOfObservingToItsEnd() {
        let observingEverySecond = WorkMacOSMustNotNapThrough()
        let observation = ObservationMacOSMustNotNapThrough(ObservationThatObservesNothing(), observingEverySecond: observingEverySecond)
        XCTAssertFalse(observingEverySecond.isUnderway)
        observation.start(at: .standard)
        XCTAssertTrue(observingEverySecond.isUnderway)
        observation.stop()
        XCTAssertFalse(observingEverySecond.isUnderway)
    }
}
