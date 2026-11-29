// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class SealedReportTests: XCTestCase {
    private struct SharedCases: Decodable {
        struct Case: Decodable {
            let `case`: String
            let sealed: String
            let keptKey: String?
            let isOpened: Bool
            let refusal: SealedReportOpening.Refusal?
        }

        let keptKey: String
        let cases: [Case]
    }

    private struct SealedByCryptoKit: Decodable {
        let keptKey: String
        let sealed: String
    }

    private static let byteCountOfTheClearPart = 89
    private static let byteCountOfTheTag = 16
    private static let keptKeyOfAnotherPairUnderTheSameInvitation = "another key held under the same invitation"

    private func sharedCases() throws -> SharedCases {
        try JSONDecoder().decode(SharedCases.self, from: SharedFixtures.format("sealed-report-cases.json"))
    }

    private func reportInTheFormatsPage() throws -> Data {
        try SharedFixtures.format("report.json")
    }

    private func refusal(toOpen sealed: Data, with keptKey: KeptKey?) -> SealedReportOpening.Refusal? {
        do {
            _ = try SealedReportOpening.open(sealed, with: keptKey)
            return nil
        } catch {
            return error as? SealedReportOpening.Refusal
        }
    }

    func testEverySharedCaseOpensOrIsRefusedAsTheSiteOpensOrRefusesIt() throws {
        let shared = try sharedCases()
        let report = try reportInTheFormatsPage()
        XCTAssertTrue(shared.cases.contains { $0.isOpened } && shared.cases.contains { $0.refusal == .otherInvitation })
        for sharedCase in shared.cases {
            let sealed = try XCTUnwrap(Data(base64url: sharedCase.sealed), sharedCase.case)
            let keptKey = try sharedCase.keptKey.map { try XCTUnwrap(KeptKey($0), sharedCase.case) }
            do {
                let opened = try SealedReportOpening.open(sealed, with: keptKey)
                XCTAssertTrue(sharedCase.isOpened, sharedCase.case)
                XCTAssertEqual(opened, report, sharedCase.case)
            } catch let refusal as SealedReportOpening.Refusal {
                XCTAssertFalse(sharedCase.isOpened, sharedCase.case)
                XCTAssertEqual(refusal, sharedCase.refusal, sharedCase.case)
            }
        }
    }

    func testTheSharedReportSealedByCryptoKitOpensToTheReportInTheFormatsPage() throws {
        let shared = try JSONDecoder().decode(SealedByCryptoKit.self, from: SharedFixtures.format("sealed-report-by-cryptokit.json"))
        let sealed = try XCTUnwrap(Data(base64url: shared.sealed))
        XCTAssertEqual(try SealedReportOpening.open(sealed, with: KeptKey(shared.keptKey)), try reportInTheFormatsPage())
    }

    func testWhatIsSealedOpensWithTheReadingKeyToTheExactBytesOfTheReport() throws {
        let report = try reportInTheFormatsPage()
        let sealed = try SealedReport(sealing: report, under: .example())
        XCTAssertEqual(try SealedReportOpening.open(sealed.bytes, with: .example), report)
    }

    func testAReportTheCoreConcludedIsSealedAroundTheExactBytesTheCoreAnswered() throws {
        let session = CoreSession(writtenBy: .example)
        _ = try session.begin(invitation: .example(), startedAt: Date(timeIntervalSince1970: 1_800_000_000), isRehearsal: false)
        let concluded = try session.conclude(endedAt: Date(timeIntervalSince1970: 1_800_000_180), endedBy: .candidate)
        let sealed = try SealedReport(sealing: concluded.reportAsTheCoreWroteIt, under: .example())
        XCTAssertEqual(try SealedReportOpening.open(sealed.bytes, with: .example), concluded.reportAsTheCoreWroteIt)
    }

    func testTheBytesAreTheMarkerTheVersionTheInvitationsIdAPointThePackedReportAndATag() throws {
        let report = try reportInTheFormatsPage()
        let sealed = try SealedReport(sealing: report, under: .example()).bytes
        let packed = try (report as NSData).compressed(using: .zlib) as Data
        XCTAssertEqual(sealed.prefix(7), Data("SAPIENS".utf8))
        XCTAssertEqual(sealed[7], 1)
        XCTAssertEqual(sealed[8..<24], Data(base64url: Invitation.example().id))
        XCTAssertEqual(sealed[24], 4, "the ephemeral key is an uncompressed point")
        XCTAssertEqual(sealed.count, Self.byteCountOfTheClearPart + packed.count + Self.byteCountOfTheTag)
        XCTAssertLessThan(sealed.count, report.count, "packed, so that most reports fit in a link")
    }

    func testItCannotBeOpenedWithAnotherKeyOrWithNone() throws {
        let sealed = try SealedReport(sealing: try reportInTheFormatsPage(), under: .example()).bytes
        let another = try XCTUnwrap(sharedCases().cases.first { $0.case == Self.keptKeyOfAnotherPairUnderTheSameInvitation }?.keptKey)
        XCTAssertEqual(refusal(toOpen: sealed, with: KeptKey(another)), .changed)
        XCTAssertEqual(refusal(toOpen: sealed, with: nil), .noKey)
    }

    func testNothingOfTheReportCanBeReadInTheSealedBytes() throws {
        let report = try reportInTheFormatsPage()
        let sealed = try SealedReport(sealing: report, under: .example()).bytes
        let packed = try (report as NSData).compressed(using: .zlib) as Data
        for wordOfTheReport in ["Northwind", "Helper", "hiddenAssistant", "OpenAI", "notCovered"] {
            XCTAssertNil(sealed.range(of: Data(wordOfTheReport.utf8)), wordOfTheReport)
        }
        XCTAssertNil(sealed.range(of: packed.prefix(16)), "the packed report is encrypted, not only packed")
    }

    func testAChangeToAnyByteMakesItUnopenable() throws {
        let sealed = try SealedReport(sealing: try reportInTheFormatsPage(), under: .example()).bytes
        for place in sealed.indices {
            var changed = sealed
            changed[place] ^= 0x01
            XCTAssertNotNil(refusal(toOpen: changed, with: .example), "byte \(place)")
        }
    }

    func testEveryReportIsSealedWithANewKeySoTheSameReportNeverSealsToTheSameBytes() throws {
        let report = try reportInTheFormatsPage()
        let first = try SealedReport(sealing: report, under: .example()).bytes
        let second = try SealedReport(sealing: report, under: .example()).bytes
        XCTAssertNotEqual(first[24..<89], second[24..<89], "the ephemeral key")
        XCTAssertNotEqual(first.dropFirst(Self.byteCountOfTheClearPart), second.dropFirst(Self.byteCountOfTheClearPart))
    }

    func testAReportSealedUnderOneInvitationDoesNotOpenUnderAnothersId() throws {
        let report = try reportInTheFormatsPage()
        let underAnotherId = try SealedReport(sealing: report, under: .example(id: "AAECAwQFBgcICQoLDA0ODw")).bytes
        XCTAssertEqual(refusal(toOpen: underAnotherId, with: .example), .otherInvitation)
        var movedBack = underAnotherId
        movedBack.replaceSubrange(8..<24, with: try XCTUnwrap(Data(base64url: Invitation.example().id)))
        XCTAssertEqual(refusal(toOpen: movedBack, with: .example), .changed)
    }

    func testAReportIsNotSealedToAKeyThatIsNoPointOnTheCurve() throws {
        let offTheCurve = (Data([4]) + Data(repeating: 1, count: 64)).base64url
        XCTAssertThrowsError(try SealedReport(sealing: try reportInTheFormatsPage(), under: .example(reportKey: offTheCurve)))
        XCTAssertThrowsError(try SealedReport(sealing: try reportInTheFormatsPage(), under: .example(id: "c2hvcnQ")))
    }
}
