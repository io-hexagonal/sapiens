// SPDX-License-Identifier: AGPL-3.0-only
import CryptoKit
import Foundation

struct KeptKey {
    private static let partCount = 3

    static let example = KeptKey("q3J8m0Yw2bq1sVfXkT9cUA.AQIDBAUGBwgJCgsMDQ4PEBESExQVFhcYGRobHB0eHyA."
        + "BFFcPW6545a5BNP-yn9U_c0MwemXvzddylFa0KbDtANfRTa-OlDzGPv5pUdZAqIhUCvvDVfgjFOyzApW8X2fk1Q")

    let invitationId: Data
    let readingKey: P256.KeyAgreement.PrivateKey
    let reportKey: String

    init?(_ asOneLineOfText: String) {
        let parts = asOneLineOfText.split(separator: ".", omittingEmptySubsequences: false).map(String.init)
        guard parts.count == Self.partCount, let invitationId = Data(base64url: parts[0]), let scalar = Data(base64url: parts[1]),
              let readingKey = try? P256.KeyAgreement.PrivateKey(rawRepresentation: scalar) else { return nil }
        self.invitationId = invitationId
        self.readingKey = readingKey
        reportKey = parts[2]
    }
}
