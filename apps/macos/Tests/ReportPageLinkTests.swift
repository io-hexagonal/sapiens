// SPDX-License-Identifier: AGPL-3.0-only
#if DEBUG
import XCTest

final class ReportPageLinkTests: XCTestCase {
    private var directory: URL!
    private var reports: ReportFiles!

    override func setUpWithError() throws {
        directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        reports = ReportFiles(directory: directory)
    }

    override func tearDownWithError() throws {
        try? FileManager.default.removeItem(at: directory)
    }

    private func bytesInTheFragment(of link: ReportPageLink) throws -> Data {
        let fragment = try XCTUnwrap(link.address.fragment)
        let base64 = fragment.replacingOccurrences(of: "-", with: "+").replacingOccurrences(of: "_", with: "/")
        let padded = base64 + String(repeating: "=", count: (4 - base64.count % 4) % 4)
        return try XCTUnwrap(Data(base64Encoded: padded))
    }

    func testTheFragmentCarriesTheSavedReportOfARehearsalByteForByte() throws {
        let session = CoreSession(writtenBy: .example)
        _ = try session.begin(invitation: nil, startedAt: Date(timeIntervalSince1970: 1_800_000_000), isRehearsal: true)
        let concluded = try session.conclude(endedAt: Date(timeIntervalSince1970: 1_800_000_180), endedBy: .candidate)
        let file = try reports.write(concluded.reportAsTheCoreWroteIt, title: "Rehearsal", date: "2027-01-15", isRehearsal: true)

        let link = try ReportPageLink(siteAddress: try XCTUnwrap(URL(string: "http://127.0.0.1:8765")), reportFile: file)

        XCTAssertEqual(try bytesInTheFragment(of: link), concluded.reportAsTheCoreWroteIt)
    }

    func testTheFragmentCarriesTheReportInTheFormatsPageByteForByte() throws {
        let report = try SharedFixtures.format("report.json")
        let file = try reports.write(report, title: "Senior engineer interview", date: "2026-12-04", isRehearsal: false)

        let link = try ReportPageLink(siteAddress: try XCTUnwrap(URL(string: "http://127.0.0.1:8765")), reportFile: file)

        XCTAssertEqual(try bytesInTheFragment(of: link), report)
    }

    func testTheLinkLeadsToTheReportPageOfTheSite() throws {
        let file = try reports.write(Data("{}".utf8), title: "Interview", date: "2026-12-04", isRehearsal: false)

        let onThisMac = try ReportPageLink(siteAddress: try XCTUnwrap(URL(string: "http://127.0.0.1:8765")), reportFile: file)
        let published = try ReportPageLink(siteAddress: try XCTUnwrap(URL(string: "https://example.github.io/sapiens")), reportFile: file)

        XCTAssertEqual(onThisMac.address.absoluteString, "http://127.0.0.1:8765/report/#e30")
        XCTAssertEqual(published.address.absoluteString, "https://example.github.io/sapiens/report/#e30")
    }

    func testTheBytesAreWrittenWithTheURLAlphabetAndNoPadding() {
        XCTAssertEqual(ReportPageLink.base64url(Data([0xFB, 0xFF])), "-_8")
        XCTAssertEqual(ReportPageLink.base64url(Data([0])), "AA")
    }

    func testAReportFileThatIsNotThereGivesNoLink() throws {
        let missing = directory.appendingPathComponent("missing.sapiens.json")
        XCTAssertThrowsError(try ReportPageLink(siteAddress: try XCTUnwrap(URL(string: "http://127.0.0.1:8765")), reportFile: missing))
    }
}
#endif
