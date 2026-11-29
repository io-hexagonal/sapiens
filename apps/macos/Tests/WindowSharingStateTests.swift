// SPDX-License-Identifier: AGPL-3.0-only
import CoreGraphics
import XCTest

final class WindowSharingStateTests: XCTestCase {
    private let sharesNothing = Int(CGWindowSharingType.none.rawValue)
    private let sharesToBeRead = Int(CGWindowSharingType.readOnly.rawValue)

    func testAWindowThatSharesNothingHidesFromCaptureWhenTheStateCanBeRead() {
        XCTAssertTrue(WindowSharingState(reported: sharesNothing, canBeRead: true).isHiddenFromCapture)
        XCTAssertFalse(WindowSharingState(reported: sharesToBeRead, canBeRead: true).isHiddenFromCapture)
        XCTAssertFalse(WindowSharingState(reported: nil, canBeRead: true).isHiddenFromCapture)
    }

    func testNoWindowHidesFromCaptureWhenTheStateCannotBeRead() {
        for reported in [sharesNothing, sharesToBeRead, nil] {
            XCTAssertFalse(WindowSharingState(reported: reported, canBeRead: false).isHiddenFromCapture)
        }
    }
}
