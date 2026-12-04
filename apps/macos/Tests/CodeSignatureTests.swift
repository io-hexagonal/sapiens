// SPDX-License-Identifier: AGPL-3.0-only
import Security
import XCTest

final class CodeSignatureTests: XCTestCase {
    private var folder = URL(fileURLWithPath: NSTemporaryDirectory())

    override func setUpWithError() throws {
        folder = FileManager.default.temporaryDirectory.appendingPathComponent("SapiensTests-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
    }

    override func tearDown() {
        try? FileManager.default.removeItem(at: folder)
    }

    private func copyOfAProgramOfTheSystem(named name: String, signedWith arguments: [String]) throws -> String {
        let copy = folder.appendingPathComponent(name)
        try FileManager.default.copyItem(at: URL(fileURLWithPath: "/bin/echo"), to: copy)
        let codesign = Process()
        codesign.executableURL = URL(fileURLWithPath: "/usr/bin/codesign")
        codesign.arguments = arguments + [copy.path]
        codesign.standardError = Pipe()
        try codesign.run()
        codesign.waitUntilExit()
        try XCTSkipUnless(codesign.terminationStatus == 0, "codesign could not change the copy on this Mac")
        return copy.path
    }

    func testOnlyASignatureThatLeadsBackToAppleIsADevelopers() {
        XCTAssertEqual(CodeSignature.signature(whenTheCheckForADeveloperIdentityAnswers: errSecSuccess), .developer)
    }

    func testASignatureThatIsValidButDoesNotLeadBackToAppleWasMadeWithoutADeveloperIdentity() {
        XCTAssertEqual(CodeSignature.signature(whenTheCheckForADeveloperIdentityAnswers: errSecCSReqFailed), .selfSigned)
        XCTAssertEqual(CodeSignature.signature(whenTheCheckForADeveloperIdentityAnswers: OSStatus(CSSMERR_TP_NOT_TRUSTED)), .selfSigned)
    }

    func testACheckThatFailsForAnyOtherReasonIsNeverHeldAgainstAnApp() {
        for answer in [errSecCSSignatureFailed, errSecCSBadResource, errSecCSStaticCodeChanged, errSecCSUnsigned, errSecCSStaticCodeNotFound,
                       errSecInternalComponent] {
            XCTAssertEqual(CodeSignature.signature(whenTheCheckForADeveloperIdentityAnswers: answer), .unknown, "\(answer)")
        }
    }

    func testAProgramOfTheSystemIsSignedByADeveloper() {
        XCTAssertEqual(CodeSignature.read(root: "/bin/echo"), .developer)
        XCTAssertEqual(CodeSignature.read(root: "/System/Applications/Calculator.app"), .developer)
    }

    func testAProgramThatIsNotThereHasASignatureThatIsNotKnown() {
        XCTAssertEqual(CodeSignature.read(root: folder.appendingPathComponent("gone").path), .unknown)
    }

    func testAProgramWithNoSignatureIsUnsigned() throws {
        XCTAssertEqual(CodeSignature.read(root: try copyOfAProgramOfTheSystem(named: "unsigned", signedWith: ["--remove-signature"])), .unsigned)
    }

    func testAProgramSignedWithNoIdentityAtAllIsSelfSigned() throws {
        XCTAssertEqual(CodeSignature.read(root: try copyOfAProgramOfTheSystem(named: "ad-hoc", signedWith: ["--force", "--sign", "-"])),
                       .selfSigned)
    }

    func testAProgramWhoseCodeNoLongerMatchesItsSignatureIsNotKnownAndNeverADevelopers() throws {
        let changed = folder.appendingPathComponent("changed")
        try FileManager.default.copyItem(at: URL(fileURLWithPath: "/bin/echo"), to: changed)
        var bytes = try Data(contentsOf: changed)
        let somewhereInTheCodeOfEveryArchitecture = stride(from: bytes.count / 8, to: bytes.count * 7 / 8, by: 512)
        for offset in somewhereInTheCodeOfEveryArchitecture { bytes[offset] ^= 0xFF }
        try bytes.write(to: changed)
        XCTAssertEqual(CodeSignature.read(root: changed.path), .unknown)
    }
}
