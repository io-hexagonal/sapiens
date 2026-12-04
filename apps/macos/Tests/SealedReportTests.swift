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

    private static let byteCountOfTheClearPart = SealedReportOpening.byteCountOfTheClearPart
    private static let byteCountOfTheTag = SealedReportOpening.byteCountOfTheTag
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
        XCTAssertEqual(shared.cases.filter { $0.refusal == .invitationChanged }.count, 6)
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

    func testTheBytesAreTheMarkerTheVersionTheInvitationsIdAPointOneBucketAndATag() throws {
        let report = try reportInTheFormatsPage()
        let sealed = try SealedReport(sealing: report, under: .example()).bytes
        XCTAssertEqual(sealed.prefix(7), Data("SAPIENS".utf8))
        XCTAssertEqual(sealed[7], 2)
        XCTAssertEqual(sealed[8..<24], Data(base64url: Invitation.example().id))
        XCTAssertEqual(sealed[24], 4, "the ephemeral key is an uncompressed point")
        XCTAssertEqual(sealed.count, Self.byteCountOfTheClearPart + SealedReport.byteCountOfABucket + Self.byteCountOfTheTag)
    }

    func testWhatIsSealedIsTheLengthOfThePackedReportThePackedReportAndZerosToAWholeBucket() throws {
        let packed = Data(repeating: 0xAB, count: 1000)
        let padded = SealedReport.padded(packed)
        XCTAssertEqual(padded.count, 16_384)
        XCTAssertEqual(Array(padded.prefix(4)), [0, 0, 0x03, 0xE8])
        XCTAssertEqual(padded[4..<1004], packed)
        XCTAssertTrue(padded.suffix(from: 1004).allSatisfy { $0 == 0 })
        XCTAssertEqual(SealedReport.padded(Data(count: 16_380)).count, 16_384, "a report that fills its bucket is given no padding")
        XCTAssertEqual(SealedReport.padded(Data(count: 16_381)).count, 32_768)
        XCTAssertEqual(SealedReport.padded(Data()).count, 16_384)
    }

    func testAReportIsSealedToTheSameLengthWhetherItHoldsAFindingWithItsIconOrNoFindingAtAll() throws {
        let withAFinding = try reportInTheFormatsPage()
        var json = try XCTUnwrap(JSONSerialization.jsonObject(with: withAFinding) as? [String: Any])
        var apps = try XCTUnwrap(json["apps"] as? [[String: Any]])
        apps[0]["finding"] = NSNull()
        apps[0]["icon"] = NSNull()
        json["apps"] = apps
        let withNoFinding = try JSONSerialization.data(withJSONObject: json)
        var withAnIconOfFiveThousandBytes = try XCTUnwrap(JSONSerialization.jsonObject(with: withAFinding) as? [String: Any])
        var appsWithAnIcon = try XCTUnwrap(withAnIconOfFiveThousandBytes["apps"] as? [[String: Any]])
        let image = Data([0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]) + Data((0..<5000).map { _ in UInt8.random(in: 0...255) })
        appsWithAnIcon[0]["icon"] = "data:image/png;base64," + image.base64EncodedString()
        withAnIconOfFiveThousandBytes["apps"] = appsWithAnIcon
        let withALargeIcon = try JSONSerialization.data(withJSONObject: withAnIconOfFiveThousandBytes)

        let lengths = try [withAFinding, withNoFinding, withALargeIcon].map { try SealedReport(sealing: $0, under: .example()).bytes.count }
        XCTAssertEqual(Set(lengths), [Self.byteCountOfTheClearPart + SealedReport.byteCountOfABucket + Self.byteCountOfTheTag])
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
        for place in sealed.indices where place < 400 || place >= sealed.count - 400 || place % 61 == 0 {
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
