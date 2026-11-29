// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class SessionWordingTests: XCTestCase {
    private let locale = Locale(identifier: "en_GB")
    private let utc = TimeZone(identifier: "UTC")!
    private let tenFortyFive = Date(timeIntervalSince1970: 1_796_381_100)

    func testTheSessionSaysWhoItIsForAndWhenTheMinutesRunOut() {
        let wording = SessionWording(invitation: .example(), endsAt: tenFortyFive)
        XCTAssertEqual(wording.forWhom, "For Dana Okafor at Northwind")
        XCTAssertEqual(wording.whenItEnds(locale: locale, timeZone: utc), "The session ends at 10:45")
    }

    func testEndingItSaysTheMomentTheReportWillGiveAsItsEnd() {
        XCTAssertEqual(SessionWording.whatTheReportWillSay(endingAt: tenFortyFive - 840, locale: locale, timeZone: utc),
                       "The report will say that you ended it, at 10:31.")
    }

    func testTheDockSaysUntilWhenTheSessionRuns() {
        XCTAssertEqual(SessionWording.runningUntil(tenFortyFive, locale: locale, timeZone: utc), "Session running until 10:45")
    }
}
