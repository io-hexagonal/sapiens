// SPDX-License-Identifier: AGPL-3.0-only
import CryptoKit
import Foundation

struct SealedReport: Equatable {
    enum Failure: LocalizedError {
        case noInvitationToSealUnder
        case idIsNotSixteenBytes

        var errorDescription: String? {
            switch self {
            case .noInvitationToSealUnder: "The session has no invitation, so its report has no key to be sealed to."
            case .idIsNotSixteenBytes: "The invitation's id is not 16 bytes, so its report cannot be sealed under it."
            }
        }
    }

    static let markerOfASealedReport = Data("SAPIENS".utf8)
    static let versionOfTheSeal: UInt8 = 2
    static let byteCountOfABucket = 16_384
    static let byteCountOfTheStatedLength = 4
    static let byteCountOfAnInvitationId = 16
    static let byteCountOfTheKey = 32
    static let byteCountOfTheNonce = 12

    let bytes: Data

    init(sealing reportAsTheCoreWroteIt: Data, under invitation: Invitation) throws {
        guard let id = Data(base64url: invitation.id), id.count == Self.byteCountOfAnInvitationId else {
            throw Failure.idIsNotSixteenBytes
        }
        let reportKey = try ReportKey(invitation.reportKey)
        let packed = try (reportAsTheCoreWroteIt as NSData).compressed(using: .zlib) as Data
        let ephemeral = P256.KeyAgreement.PrivateKey()
        let ephemeralPoint = ephemeral.publicKey.x963Representation
        let header = Self.markerOfASealedReport + [Self.versionOfTheSeal] + id
        let clearPart = header + ephemeralPoint
        let secret = try ephemeral.sharedSecretFromKeyAgreement(with: reportKey.point)
        let keyAndNonce = secret.hkdfDerivedSymmetricKey(using: SHA256.self, salt: ephemeralPoint + reportKey.bytes, sharedInfo: header,
                                                         outputByteCount: Self.byteCountOfTheKey + Self.byteCountOfTheNonce)
            .withUnsafeBytes { Data($0) }
        let box = try AES.GCM.seal(Self.padded(packed), using: SymmetricKey(data: keyAndNonce.prefix(Self.byteCountOfTheKey)),
                                   nonce: AES.GCM.Nonce(data: keyAndNonce.suffix(Self.byteCountOfTheNonce)), authenticating: clearPart)
        bytes = clearPart + box.ciphertext + box.tag
    }

    static func padded(_ packed: Data) -> Data {
        let statedLength = withUnsafeBytes(of: UInt32(packed.count).bigEndian) { Data($0) }
        let unpadded = statedLength + packed
        let bucketCount = (unpadded.count + byteCountOfABucket - 1) / byteCountOfABucket
        return unpadded + Data(count: bucketCount * byteCountOfABucket - unpadded.count)
    }
}
