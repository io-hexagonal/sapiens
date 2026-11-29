// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class ReportMailTests: XCTestCase {
    private let site = URL(string: "https://sapiens.example")!
    private let file = URL(fileURLWithPath: "/Users/candidate/Library/Application Support/Sapiens/Reports/Senior engineer interview 2026-12-04.sapiens")

    private func mail(under invitation: Invitation = .example()) -> ReportMail {
        ReportMail(attaching: file, under: invitation, siteAddress: site)
    }

    func testTheDraftIsAddressedToTheInterviewersEmailAndToNobodyElse() {
        XCTAssertEqual(mail().recipient, "dana.okafor@northwind.example")
    }

    func testTheReportAlwaysTravelsAsTheAttachedFileSoThatHowItTravelsSaysNothingOfWhatItHolds() {
        XCTAssertEqual(mail().attachment, file)
        XCTAssertFalse(mail().body.contains("#"), "no part of the report is in the words of the draft")
        XCTAssertTrue(mail().body.contains("Senior engineer interview 2026-12-04.sapiens"), mail().body)
        XCTAssertTrue(mail().body.hasSuffix("https://sapiens.example/report/"), mail().body)
    }

    func testTheSubjectNamesTheInterviewOnOneLine() {
        XCTAssertEqual(mail().subject, "Sapiens report: Senior engineer interview")
        XCTAssertEqual(mail(under: .example(title: "Round 2\r\nBcc: someone@else.example")).subject,
                       "Sapiens report: Round 2  Bcc: someone@else.example")
    }
}
