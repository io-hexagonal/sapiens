// SPDX-License-Identifier: AGPL-3.0-only
#if DEBUG
import XCTest

final class ReportPageLinkTests: XCTestCase {
    private let siteOnThisMac = URL(string: "http://127.0.0.1:8765")!

    private func bytesInTheFragment(of link: ReportPageLink) throws -> Data {
        try XCTUnwrap(Data(base64url: try XCTUnwrap(link.address.fragment)))
    }

    func testTheFragmentCarriesTheReportOfARehearsalByteForByte() throws {
        let session = CoreSession(writtenBy: .example)
        _ = try session.begin(invitation: nil, startedAt: Date(timeIntervalSince1970: 1_800_000_000), isRehearsal: true)
        let concluded = try session.conclude(endedAt: Date(timeIntervalSince1970: 1_800_000_180), endedBy: .candidate)

        let link = try XCTUnwrap(ReportPageLink(siteAddress: siteOnThisMac, reportAsTheCoreWroteIt: concluded.reportAsTheCoreWroteIt))

        XCTAssertEqual(try bytesInTheFragment(of: link), concluded.reportAsTheCoreWroteIt)
    }

    func testTheFragmentCarriesTheReportOfASessionAsTheCoreWroteItAndNotAsItWasSealed() throws {
        let report = try SharedFixtures.format("report.json")

        let link = try XCTUnwrap(ReportPageLink(siteAddress: siteOnThisMac, reportAsTheCoreWroteIt: report))

        XCTAssertEqual(try bytesInTheFragment(of: link), report)
        XCTAssertTrue(try XCTUnwrap(link.address.fragment).hasPrefix("ewog"), "a plain report starts with a brace, which the page reads as not sealed")
    }

    func testTheLinkLeadsToTheReportPageOfTheSite() throws {
        let published = try XCTUnwrap(URL(string: "https://example.github.io/sapiens"))
        XCTAssertEqual(ReportPageLink(siteAddress: siteOnThisMac, reportAsTheCoreWroteIt: Data("{}".utf8))?.address.absoluteString,
                       "http://127.0.0.1:8765/report/#e30")
        XCTAssertEqual(ReportPageLink(siteAddress: published, reportAsTheCoreWroteIt: Data("{}".utf8))?.address.absoluteString,
                       "https://example.github.io/sapiens/report/#e30")
    }
}
#endif
