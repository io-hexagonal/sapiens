// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

extension Data {
    private static let charactersInAGroup = 4

    init?(base64url text: String) {
        let isBase64urlWithoutPadding = text.utf8.allSatisfy { character in
            switch character {
            case UInt8(ascii: "A")...UInt8(ascii: "Z"), UInt8(ascii: "a")...UInt8(ascii: "z"), UInt8(ascii: "0")...UInt8(ascii: "9"),
                 UInt8(ascii: "-"), UInt8(ascii: "_"): true
            default: false
            }
        }
        guard isBase64urlWithoutPadding else { return nil }
        let standard = text.replacingOccurrences(of: "-", with: "+").replacingOccurrences(of: "_", with: "/")
        let missing = (Self.charactersInAGroup - standard.count % Self.charactersInAGroup) % Self.charactersInAGroup
        self.init(base64Encoded: standard + String(repeating: "=", count: missing))
    }

    var base64url: String {
        base64EncodedString()
            .replacingOccurrences(of: "+", with: "-")
            .replacingOccurrences(of: "/", with: "_")
            .replacingOccurrences(of: "=", with: "")
    }
}
