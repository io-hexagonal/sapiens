// SPDX-License-Identifier: AGPL-3.0-only
import Foundation
import Security

enum CodeSignature {
    private static let requirementOfApplesOwnCode = "anchor apple"
    private static let requirementOfADeveloperIdentity = "anchor apple generic"
    private static let answerWhenTheCertificateIsNotTrusted = OSStatus(CSSMERR_TP_NOT_TRUSTED)
    private static let checkingTheCodeAndNotEveryResourceOfABundle = SecCSFlags(rawValue: kSecCSDoNotValidateResources)

    static func read(root: String) -> Signature {
        guard let code = code(root: root),
              let facts = signingInformation(of: code, SecCSFlags(rawValue: kSecCSSigningInformation)) else { return .unknown }
        guard facts[kSecCodeInfoIdentifier as String] is String else { return .unsigned }
        let flags = facts[kSecCodeInfoFlags as String] as? UInt32 ?? 0
        let isAdHoc = flags & SecCodeSignatureFlags.adhoc.rawValue != 0
        if isAdHoc { return .selfSigned }
        guard let answer = answer(checking: code, against: requirementOfADeveloperIdentity) else { return .unknown }
        return signature(whenTheCheckForADeveloperIdentityAnswers: answer)
    }

    static func signature(whenTheCheckForADeveloperIdentityAnswers answer: OSStatus) -> Signature {
        switch answer {
        case errSecSuccess: .developer
        case errSecCSReqFailed, answerWhenTheCertificateIsNotTrusted: .selfSigned
        default: .unknown
        }
    }

    static func identifier(root: String) -> String? {
        code(root: root).flatMap { signingInformation(of: $0, []) }?[kSecCodeInfoIdentifier as String] as? String
    }

    static func isSignedByApple(root: String) -> Bool {
        code(root: root).flatMap { answer(checking: $0, against: requirementOfApplesOwnCode) } == errSecSuccess
    }

    private static func code(root: String) -> SecStaticCode? {
        var code: SecStaticCode?
        guard SecStaticCodeCreateWithPath(URL(fileURLWithPath: root) as CFURL, [], &code) == errSecSuccess else { return nil }
        return code
    }

    private static func signingInformation(of code: SecStaticCode, _ flags: SecCSFlags) -> [String: Any]? {
        var info: CFDictionary?
        guard SecCodeCopySigningInformation(code, flags, &info) == errSecSuccess else { return nil }
        return info as? [String: Any]
    }

    private static func answer(checking code: SecStaticCode, against requirement: String) -> OSStatus? {
        var compiled: SecRequirement?
        guard SecRequirementCreateWithString(requirement as CFString, [], &compiled) == errSecSuccess, let compiled else { return nil }
        return SecStaticCodeCheckValidity(code, checkingTheCodeAndNotEveryResourceOfABundle, compiled)
    }
}
