// SPDX-License-Identifier: AGPL-3.0-only
import CryptoKit
import Foundation

struct ReportKey {
    struct NotAPointOnTheCurve: LocalizedError {
        var errorDescription: String? { "reportKey is not a point on the curve P-256" }
    }

    let point: P256.KeyAgreement.PublicKey
    let bytes: Data

    init(_ asTheInvitationWritesIt: String) throws {
        guard let bytes = Data(base64url: asTheInvitationWritesIt),
              let point = try? P256.KeyAgreement.PublicKey(x963Representation: bytes) else { throw NotAPointOnTheCurve() }
        self.point = point
        self.bytes = bytes
    }
}
