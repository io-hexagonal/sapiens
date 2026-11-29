// SPDX-License-Identifier: AGPL-3.0-only
import CryptoKit
import Foundation

enum SealedReportOpening {
    enum Refusal: String, Decodable, Error {
        case notSealed, unknownVersion, noKey, otherInvitation, changed, invalid, invitationChanged
    }

    private static let byteCountOfTheHeader = 24
    private static let byteCountOfAPoint = 65
    private static let byteCountOfTheClearPart = byteCountOfTheHeader + byteCountOfAPoint
    private static let byteCountOfTheTag = 16
    private static let fewestBytes = byteCountOfTheClearPart + byteCountOfTheTag
    private static let mostBytesOfAReport = 4_194_304

    static func open(_ sealedBytes: Data, with keptKey: KeptKey?) throws -> Data {
        let sealed = Data(sealedBytes)
        guard sealed.count >= fewestBytes, sealed.prefix(SealedReport.markerOfASealedReport.count) == SealedReport.markerOfASealedReport else { throw Refusal.notSealed }
        guard sealed[SealedReport.markerOfASealedReport.count] == SealedReport.versionOfTheSeal else { throw Refusal.unknownVersion }
        guard let keptKey else { throw Refusal.noKey }
        let header = sealed.prefix(byteCountOfTheHeader)
        guard header.suffix(SealedReport.byteCountOfAnInvitationId) == keptKey.invitationId else { throw Refusal.otherInvitation }
        let clearPart = sealed.prefix(byteCountOfTheClearPart)
        let ephemeralPoint = Data(clearPart.suffix(byteCountOfAPoint))
        guard let padded = paddedReport(in: sealed, header: Data(header), ephemeralPoint: ephemeralPoint, keptKey: keptKey) else {
            throw Refusal.changed
        }
        guard let packed = packedReport(in: padded),
              let reportAsTheCoreWroteIt = try? (packed as NSData).decompressed(using: .zlib) as Data,
              reportAsTheCoreWroteIt.count <= mostBytesOfAReport,
              let report = try? JSONDecoder().decode(SessionReport.self, from: reportAsTheCoreWroteIt) else { throw Refusal.invalid }
        guard let invitation = report.invitation, Data(base64url: invitation.id) == keptKey.invitationId,
              invitation.reportKey == keptKey.reportKey,
              Data(SHA256.hash(data: asItsLinkCarriesIt(invitation))) == keptKey.invitationDigest else { throw Refusal.invitationChanged }
        return reportAsTheCoreWroteIt
    }

    static func asItsLinkCarriesIt(_ invitation: Invitation) -> Data {
        let fields: [(String, Encodable)] = [
            ("version", invitation.version), ("id", invitation.id), ("company", invitation.company), ("logo", invitation.logo),
            ("interviewer", invitation.interviewer), ("interviewerEmail", invitation.interviewerEmail), ("title", invitation.title),
            ("startsAt", invitation.startsAt), ("minutes", invitation.minutes), ("policy", invitation.policy.rawValue),
            ("level", invitation.level.rawValue), ("reportKey", invitation.reportKey),
        ]
        let encoder = JSONEncoder()
        encoder.outputFormatting = .withoutEscapingSlashes
        let written = fields.map { name, value in
            "\"\(name)\":" + String(decoding: (try? encoder.encode(value)) ?? Data("null".utf8), as: UTF8.self)
        }
        return Data("{\(written.joined(separator: ","))}".utf8)
    }

    private static func packedReport(in padded: Data) -> Data? {
        let padded = Data(padded)
        let prefix = SealedReport.byteCountOfTheStatedLength
        guard !padded.isEmpty, padded.count % SealedReport.byteCountOfABucket == 0 else { return nil }
        let statedLength = padded.prefix(prefix).reduce(0) { $0 << 8 | Int($1) }
        let end = prefix + statedLength
        guard end <= padded.count, padded.count - end < SealedReport.byteCountOfABucket,
              padded.suffix(from: end).allSatisfy({ $0 == 0 }) else { return nil }
        return padded.subdata(in: prefix..<end)
    }

    private static func paddedReport(in sealed: Data, header: Data, ephemeralPoint: Data, keptKey: KeptKey) -> Data? {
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
