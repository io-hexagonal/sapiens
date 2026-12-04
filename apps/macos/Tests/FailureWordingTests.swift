// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class FailureWordingTests: XCTestCase {
    func testARehearsalIsNeverCalledASession() {
        XCTAssertEqual(FailureWording.panel(for: .rehearsalNotBegun(reason: "a"), under: .example())?.leadIn,
                       "The rehearsal could not start.")
        XCTAssertEqual(FailureWording.panel(for: .rehearsalEndedWithoutReport(reason: "a"), under: .example())?.leadIn,
                       "The rehearsal ended without a report.")
        XCTAssertEqual(FailureWording.panel(for: .rehearsalEndedWithoutReport(reason: "a"), under: nil)?.statement,
                       "Nothing of it was kept.")
    }

    func testASessionThatEndedWithoutAReportSaysTheInvitationCanStillBeUsedAndWhomToTell() {
        XCTAssertEqual(FailureWording.panel(for: .sessionNotBegun(reason: "a"), under: .example()),
                       FailureWording(leadIn: "The session could not start.", statement: "Nothing was observed."))
        XCTAssertEqual(FailureWording.panel(for: .sessionEndedWithoutReport(reason: "a"), under: .example()),
                       FailureWording(leadIn: "The session ended without a report.",
                                      statement: "Nothing of it was kept, and this invitation can still be used. Tell Dana Okafor what happened."))
    }

    func testASessionCutOffBeforeItEndedSaysWhenItStartedAndWhatCanCutItOff() {
        XCTAssertEqual(FailureWording.reasonOfASessionCutOff(startedAt: Date(timeIntervalSince1970: 36_120), locale: Locale(identifier: "en_GB"),
                                                             timeZone: TimeZone(identifier: "UTC")!),
                       "It started at 10:02, and Sapiens stopped before it ended, for instance because the Mac shut down or Sapiens was forced to quit.")
    }

    func testAReportThatWasNotSavedIsNotAPanel() {
        XCTAssertNil(FailureWording.panel(for: .reportNotSaved(reason: "a"), under: .example()))
    }
}
