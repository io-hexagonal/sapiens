// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class ReportMailTests: XCTestCase {
    private let site = URL(string: "https://sapiens.example")!
    private let file = URL(fileURLWithPath: "/Users/candidate/Library/Application Support/Sapiens/Reports/Senior engineer interview 2026-12-04.sapiens")

    private func mail(carrying sealedReport: Data, under invitation: Invitation = .example()) -> ReportMail {
        ReportMail(sealedReport: sealedReport, savedAs: file, under: invitation, siteAddress: site)
    }

    func testTheDraftIsAddressedToTheInterviewersEmailAndToNobodyElse() {
        XCTAssertEqual(mail(carrying: Data([1, 2, 3])).recipient, "dana.okafor@northwind.example")
    }

    func testAReportShortEnoughForMailTravelsAsALinkWithNothingAttached() throws {
        let sealed = try SealedReport(sealing: try SharedFixtures.format("report.json"), under: .example()).bytes
        let mail = mail(carrying: sealed)
        XCTAssertNil(mail.attachment)
        XCTAssertTrue(mail.body.contains("https://sapiens.example/report/#\(sealed.base64url)"), mail.body)
    }

    func testALongerReportTravelsAsTheAttachedFileAndTheDraftSaysWhereToOpenIt() {
        let mail = mail(carrying: Data(repeating: 0xAB, count: 1477))
        XCTAssertEqual(mail.attachment, file)
        XCTAssertFalse(mail.body.contains("#"), "no part of the report is in the words of the draft")
        XCTAssertTrue(mail.body.contains("Senior engineer interview 2026-12-04.sapiens"), mail.body)
        XCTAssertTrue(mail.body.contains("https://sapiens.example/report/"), mail.body)
    }

    func testTheLongestLinkMailCarriesWholeIsStillALinkAndOneByteMoreIsAttached() {
        XCTAssertNil(mail(carrying: Data(repeating: 0xAB, count: 1476)).attachment)
        XCTAssertNotNil(mail(carrying: Data(repeating: 0xAB, count: 1477)).attachment)
    }

    func testTheSubjectNamesTheInterviewOnOneLine() {
        XCTAssertEqual(mail(carrying: Data()).subject, "Sapiens report: Senior engineer interview")
        XCTAssertEqual(mail(carrying: Data(), under: .example(title: "Round 2\r\nBcc: someone@else.example")).subject,
                       "Sapiens report: Round 2  Bcc: someone@else.example")
    }
}
