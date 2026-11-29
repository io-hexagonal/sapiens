// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class Base64urlTests: XCTestCase {
    func testBytesAreWrittenWithTheURLAlphabetAndNoPadding() {
        XCTAssertEqual(Data([0xFB, 0xFF]).base64url, "-_8")
        XCTAssertEqual(Data([0]).base64url, "AA")
        XCTAssertEqual(Data().base64url, "")
    }

    func testWhatWasWrittenIsReadBack() {
        XCTAssertEqual(Data(base64url: "-_8"), Data([0xFB, 0xFF]))
        XCTAssertEqual(Data(base64url: "AA"), Data([0]))
        XCTAssertEqual(Data(base64url: ""), Data())
        XCTAssertEqual(Data(base64url: "q3J8m0Yw2bq1sVfXkT9cUA")?.count, 16)
    }

    func testPaddingTheOtherAlphabetAndAnythingElseAreRefused() {
        XCTAssertNil(Data(base64url: "AA=="))
        XCTAssertNil(Data(base64url: "+/8"))
        XCTAssertNil(Data(base64url: "A A"))
        XCTAssertNil(Data(base64url: "A"))
    }
}
