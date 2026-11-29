// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class IconFormatTests: XCTestCase {
    private static let fieldOfTheIconInASharedCase = "/apps/0/icon"
    private static let startOfTheBase64InADataURL: Character = ","

    private func iconOfTheSharedCase(_ name: String) throws -> String {
        let cases = try XCTUnwrap(JSONSerialization.jsonObject(with: SharedFixtures.format("report-cases.json")) as? [[String: Any]])
        let sharedCase = try XCTUnwrap(cases.first { $0["case"] as? String == name }, name)
        let changes = try XCTUnwrap(sharedCase["set"] as? [String: Any], name)
        return try XCTUnwrap(changes[Self.fieldOfTheIconInASharedCase] as? String, name)
    }

    private func png(of icon: String) throws -> Data {
        let base64 = try XCTUnwrap(icon.split(separator: Self.startOfTheBase64InADataURL).last)
        return try XCTUnwrap(Data(base64Encoded: String(base64)))
    }

    func testTheLargestIconTheAppSendsIsTheLargestTheCoreAndTheSiteAccept() throws {
        let largestAccepted = try iconOfTheSharedCase("an icon of the most bytes")
        XCTAssertEqual(try png(of: largestAccepted).count, IconFormat.mostBytes)
        XCTAssertEqual(IconFormat.dataURL(ofPNG: try png(of: largestAccepted)), largestAccepted)
        XCTAssertNoThrow(try CoreSession(writtenBy: .example).learn(["Editor": Origin(icon: largestAccepted)]))
    }

    func testAnIconOneByteLargerIsNotSentBecauseTheCoreRefusesTheWholeAnswerThatCarriesIt() throws {
        let smallestRefused = try iconOfTheSharedCase("an icon one byte larger than the most")
        XCTAssertEqual(try png(of: smallestRefused).count, IconFormat.mostBytes + 1)
        XCTAssertNil(IconFormat.dataURL(ofPNG: try png(of: smallestRefused)))
        XCTAssertThrowsError(try CoreSession(writtenBy: .example).learn(["Editor": Origin(icon: smallestRefused)]))
    }
}
