// SPDX-License-Identifier: AGPL-3.0-only
import CryptoKit
import Foundation

let formats = URL(fileURLWithPath: #filePath).deletingLastPathComponent().appendingPathComponent("../core/fixtures/formats")
let nameOfThisScript = "scripts/seal-with-cryptokit.swift"
let casesFile = "sealed-report-cases.json"
let reportFile = "report.json"
let sealedFile = "sealed-report-by-cryptokit.json"
let marker = Data("SAPIENS".utf8)
let version: UInt8 = 2
let bucketByteCount = 16_384
let keyByteCount = 32
let nonceByteCount = 12

struct CasesMadeInJavaScript: Decodable {
    let keptKey: String
}

struct SealedByCryptoKit: Encodable {
    let madeBy: String
    let report: String
    let keptKey: String
    let sealed: String
}

func bytes(ofBase64url text: Substring) -> Data {
    let standard = text.replacingOccurrences(of: "-", with: "+").replacingOccurrences(of: "_", with: "/")
    return Data(base64Encoded: standard.padding(toLength: (standard.count + 3) / 4 * 4, withPad: "=", startingAt: 0)) ?? Data()
}

func base64url(of bytes: Data) -> String {
    bytes.base64EncodedString().replacingOccurrences(of: "+", with: "-").replacingOccurrences(of: "/", with: "_")
        .replacingOccurrences(of: "=", with: "")
}

func padded(_ packed: Data) -> Data {
    let unpadded = withUnsafeBytes(of: UInt32(packed.count).bigEndian) { Data($0) } + packed
    let bucketCount = (unpadded.count + bucketByteCount - 1) / bucketByteCount
    return unpadded + Data(count: bucketCount * bucketByteCount - unpadded.count)
}

func sealed(_ report: Data, underInvitation id: Data, to reportKey: Data) throws -> Data {
    let packed = padded(try (report as NSData).compressed(using: .zlib) as Data)
    let ephemeral = P256.KeyAgreement.PrivateKey()
    let point = ephemeral.publicKey.x963Representation
    let header = marker + [version] + id
    let agreed = try ephemeral.sharedSecretFromKeyAgreement(with: P256.KeyAgreement.PublicKey(x963Representation: reportKey))
    let keyAndNonce = agreed.hkdfDerivedSymmetricKey(using: SHA256.self, salt: point + reportKey, sharedInfo: header,
                                                     outputByteCount: keyByteCount + nonceByteCount)
        .withUnsafeBytes { Data($0) }
    let box = try AES.GCM.seal(packed, using: SymmetricKey(data: keyAndNonce.prefix(keyByteCount)),
                               nonce: AES.GCM.Nonce(data: keyAndNonce.suffix(nonceByteCount)), authenticating: header + point)
    return header + point + box.ciphertext + box.tag
}

let cases = try JSONDecoder().decode(CasesMadeInJavaScript.self, from: Data(contentsOf: formats.appendingPathComponent(casesFile)))
let partsOfTheKeptKey = cases.keptKey.split(separator: ".")
let report = try Data(contentsOf: formats.appendingPathComponent(reportFile))
let sealedReport = try sealed(report, underInvitation: bytes(ofBase64url: partsOfTheKeptKey[0]), to: bytes(ofBase64url: partsOfTheKeptKey[2]))
let encoder = JSONEncoder()
encoder.outputFormatting = [.prettyPrinted, .sortedKeys, .withoutEscapingSlashes]
let document = SealedByCryptoKit(madeBy: nameOfThisScript, report: reportFile, keptKey: cases.keptKey, sealed: base64url(of: sealedReport))
try (encoder.encode(document) + Data("\n".utf8)).write(to: formats.appendingPathComponent(sealedFile))
