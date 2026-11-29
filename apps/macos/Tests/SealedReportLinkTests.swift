// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class SealedReportLinkTests: XCTestCase {
    private struct SharedCases: Decodable {
        let sealed: String
        let link: String
    }

    private let site = URL(string: "https://sapiens.example")!
    private let charactersBeforeThePayload = "https://sapiens.example/report/#".count

    private func bytesWhosePayloadHas(characters: Int) -> Data {
        Data(repeating: 0xAB, count: characters * 3 / 4)
    }

    func testTheLinkIsTheOneTheSharedCasesGiveForTheSameSealedBytes() throws {
        let shared = try JSONDecoder().decode(SharedCases.self, from: SharedFixtures.format("sealed-report-cases.json"))
        let sealed = try XCTUnwrap(Data(base64url: shared.sealed))
        XCTAssertEqual(SealedReportLink(siteAddress: site, sealedReport: sealed)?.address.absoluteString, shared.link)
    }

    func testTheSealedBytesTravelAfterTheHashWhereABrowserSendsThemNowhere() throws {
        let sealed = try SealedReport(sealing: try SharedFixtures.format("report.json"), under: .example()).bytes
        let link = try XCTUnwrap(SealedReportLink(siteAddress: try XCTUnwrap(URL(string: "https://example.github.io/sapiens")),
                                                  sealedReport: sealed))
        XCTAssertTrue(link.address.absoluteString.hasPrefix("https://example.github.io/sapiens/report/#"))
        XCTAssertNil(link.address.query)
        XCTAssertEqual(Data(base64url: try XCTUnwrap(link.address.fragment)), sealed)
    }

    func testALinkOfExactlyTwoThousandCharactersIsMadeAndOneLongerIsNot() throws {
        let longestThatFits = bytesWhosePayloadHas(characters: 2000 - charactersBeforeThePayload)
        let link = try XCTUnwrap(SealedReportLink(siteAddress: site, sealedReport: longestThatFits))
        XCTAssertEqual(link.address.absoluteString.count, 2000)
        XCTAssertNil(SealedReportLink(siteAddress: site, sealedReport: longestThatFits + [0xAB]))
    }

    func testTheLengthCountsTheSitesAddressSoALongerAddressLeavesLessRoom() {
        let sealed = bytesWhosePayloadHas(characters: 2000 - charactersBeforeThePayload)
        XCTAssertNotNil(SealedReportLink(siteAddress: site, sealedReport: sealed))
        XCTAssertNil(SealedReportLink(siteAddress: URL(string: "https://sapiens.example/x")!, sealedReport: sealed))
    }
}
