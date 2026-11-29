// SPDX-License-Identifier: AGPL-3.0-only
import CryptoKit
import Foundation

struct KeptKey {
    private static let partCount = 4

    static let example = KeptKey("q3J8m0Yw2bq1sVfXkT9cUA.AQIDBAUGBwgJCgsMDQ4PEBESExQVFhcYGRobHB0eHyA."
        + "BFFcPW6545a5BNP-yn9U_c0MwemXvzddylFa0KbDtANfRTa-OlDzGPv5pUdZAqIhUCvvDVfgjFOyzApW8X2fk1Q."
        + "uYt5qc8z5okywx8jeuAY0f9uGDsAgwk3J93tpgxzwrY")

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
