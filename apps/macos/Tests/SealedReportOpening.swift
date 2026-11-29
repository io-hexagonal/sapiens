// SPDX-License-Identifier: AGPL-3.0-only
import CryptoKit
import Foundation

enum SealedReportOpening {
    enum Refusal: String, Decodable, Error {
        case notSealed, unknownVersion, noKey, otherInvitation, changed, invalid
    }

    private static let byteCountOfTheHeader = 24
    private static let byteCountOfAPoint = 65
    private static let byteCountOfTheClearPart = byteCountOfTheHeader + byteCountOfAPoint
    private static let byteCountOfTheTag = 16
    private static let fewestBytes = byteCountOfTheClearPart + byteCountOfTheTag
    private static let mostBytesOfAReport = 4_194_304

    static func open(_ sealedBytes: Data, with keptKey: KeptKey?) throws -> Data {
        let sealed = Data(sealedBytes)
        guard sealed.count >= fewestBytes, sealed.prefix(SealedReport.marker.count) == SealedReport.marker else { throw Refusal.notSealed }
        guard sealed[SealedReport.marker.count] == SealedReport.version else { throw Refusal.unknownVersion }
        guard let keptKey else { throw Refusal.noKey }
        let header = sealed.prefix(byteCountOfTheHeader)
        guard header.suffix(SealedReport.byteCountOfAnInvitationId) == keptKey.invitationId else { throw Refusal.otherInvitation }
        let clearPart = sealed.prefix(byteCountOfTheClearPart)
        let ephemeralPoint = Data(clearPart.suffix(byteCountOfAPoint))
        guard let packed = packedReport(in: sealed, header: Data(header), ephemeralPoint: ephemeralPoint, keptKey: keptKey) else {
            throw Refusal.changed
        }
        guard let reportAsTheCoreWroteIt = try? (packed as NSData).decompressed(using: .zlib) as Data,
              reportAsTheCoreWroteIt.count <= mostBytesOfAReport,
              let report = try? JSONDecoder().decode(SessionReport.self, from: reportAsTheCoreWroteIt) else { throw Refusal.invalid }
        guard let invitation = report.invitation, Data(base64url: invitation.id) == keptKey.invitationId,
              invitation.reportKey == keptKey.reportKey else { throw Refusal.otherInvitation }
        return reportAsTheCoreWroteIt
    }

    private static func packedReport(in sealed: Data, header: Data, ephemeralPoint: Data, keptKey: KeptKey) -> Data? {
        guard let reportKey = Data(base64url: keptKey.reportKey),
              let ephemeral = try? P256.KeyAgreement.PublicKey(x963Representation: ephemeralPoint),
              let secret = try? keptKey.readingKey.sharedSecretFromKeyAgreement(with: ephemeral) else { return nil }
        let keyAndNonce = secret.hkdfDerivedSymmetricKey(using: SHA256.self, salt: ephemeralPoint + reportKey, sharedInfo: header,
                                                         outputByteCount: SealedReport.byteCountOfTheKey + SealedReport.byteCountOfTheNonce)
            .withUnsafeBytes { Data($0) }
        let encrypted = sealed.dropFirst(byteCountOfTheClearPart).dropLast(byteCountOfTheTag)
        guard let nonce = try? AES.GCM.Nonce(data: keyAndNonce.suffix(SealedReport.byteCountOfTheNonce)),
              let box = try? AES.GCM.SealedBox(nonce: nonce, ciphertext: encrypted, tag: sealed.suffix(byteCountOfTheTag)) else { return nil }
        return try? AES.GCM.open(box, using: SymmetricKey(data: keyAndNonce.prefix(SealedReport.byteCountOfTheKey)),
                                 authenticating: sealed.prefix(byteCountOfTheClearPart))
    }
}
