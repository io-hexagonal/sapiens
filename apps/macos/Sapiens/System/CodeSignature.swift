// SPDX-License-Identifier: AGPL-3.0-only
import Foundation
import Security

/// Reads who signed a program from the copy on disk.
enum CodeSignature {
    static func read(root: String) -> Signature {
        var code: SecStaticCode?
        var info: CFDictionary?
        // A program that has quit and been deleted, or that cannot be read, tells us nothing.
        guard SecStaticCodeCreateWithPath(URL(fileURLWithPath: root) as CFURL, [], &code) == errSecSuccess, let code,
              SecCodeCopySigningInformation(code, SecCSFlags(rawValue: kSecCSSigningInformation), &info) == errSecSuccess,
              let facts = info as? [String: Any] else { return .unknown }
        guard facts[kSecCodeInfoIdentifier as String] is String else { return .unsigned }
        let flags = facts[kSecCodeInfoFlags as String] as? UInt32 ?? 0
        let isAdHoc = flags & SecCodeSignatureFlags.adhoc.rawValue != 0
        return isAdHoc ? .selfSigned : .developer
    }
}
