// SPDX-License-Identifier: AGPL-3.0-only
import Foundation
import Security

enum CodeSignature {
    private static let requirementOfApplesOwnCode = "anchor apple"

    static func read(root: String) -> Signature {
        guard let facts = signingInformation(root: root, SecCSFlags(rawValue: kSecCSSigningInformation)) else { return .unknown }
        guard facts[kSecCodeInfoIdentifier as String] is String else { return .unsigned }
        let flags = facts[kSecCodeInfoFlags as String] as? UInt32 ?? 0
        let isAdHoc = flags & SecCodeSignatureFlags.adhoc.rawValue != 0
        return isAdHoc ? .selfSigned : .developer
    }

    static func identifier(root: String) -> String? {
        signingInformation(root: root, [])?[kSecCodeInfoIdentifier as String] as? String
    }

    private static func signingInformation(root: String, _ flags: SecCSFlags) -> [String: Any]? {
        var code: SecStaticCode?
        var info: CFDictionary?
        guard SecStaticCodeCreateWithPath(URL(fileURLWithPath: root) as CFURL, [], &code) == errSecSuccess, let code,
              SecCodeCopySigningInformation(code, flags, &info) == errSecSuccess else { return nil }
        return info as? [String: Any]
    }

    static func isSignedByApple(root: String) -> Bool {
        var code: SecStaticCode?
        var requirement: SecRequirement?
        guard SecStaticCodeCreateWithPath(URL(fileURLWithPath: root) as CFURL, [], &code) == errSecSuccess, let code,
              SecRequirementCreateWithString(requirementOfApplesOwnCode as CFString, [], &requirement) == errSecSuccess,
              let requirement else { return false }
        let checkingTheCodeAndNotEveryResourceOfABundle = SecCSFlags(rawValue: kSecCSDoNotValidateResources)
        return SecStaticCodeCheckValidity(code, checkingTheCodeAndNotEveryResourceOfABundle, requirement) == errSecSuccess
    }
}
