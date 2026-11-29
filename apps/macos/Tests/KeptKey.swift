// SPDX-License-Identifier: AGPL-3.0-only
import CryptoKit
import Foundation

struct KeptKey {
    private static let partCount = 4

    private struct SharedCases: Decodable {
        let keptKey: String
    }

    static let example: KeptKey? = {
        guard let shared = try? JSONDecoder().decode(SharedCases.self, from: SharedFixtures.format("sealed-report-cases.json")) else { return nil }
        return KeptKey(shared.keptKey)
    }()

    let invitationId: Data
    let readingKey: P256.KeyAgreement.PrivateKey
    let reportKey: String
    let invitationDigest: Data

    init?(_ asOneLineOfText: String) {
        let parts = asOneLineOfText.split(separator: ".", omittingEmptySubsequences: false).map(String.init)
        guard parts.count == Self.partCount, let invitationId = Data(base64url: parts[0]), let scalar = Data(base64url: parts[1]),
              let readingKey = try? P256.KeyAgreement.PrivateKey(rawRepresentation: scalar),
              let invitationDigest = Data(base64url: parts[3]) else { return nil }
        self.invitationId = invitationId
        self.readingKey = readingKey
        reportKey = parts[2]
        self.invitationDigest = invitationDigest
    }
}
