// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct NetworkExtensionFacts: Equatable {
    struct SystemError: Equatable {
        let domain: String
        let code: Int
    }

    struct ActivationFailure: Equatable {
        enum Reason: Equatable {
            case unsupportedParentBundleLocation, missingEntitlement, codeSignatureInvalid, validationFailed, forbiddenBySystemPolicy, other
        }

        let reason: Reason
        let error: SystemError
    }

    enum FilterFailure: Equatable {
        case permissionDenied
        case other(SystemError)
    }

    struct ExtensionInTheSystem: Equatable {
        let bundleVersion: String
        let isEnabled: Bool
        let isAwaitingUserApproval: Bool
        let isUninstalling: Bool
    }

    var bundledVersion: String?
    var hasBeenRead = false
    var isActivating = false
    var activatedVersion: String?
    var isAwaitingUserApproval = false
    var isSwitchedOffInSystemSettings = false
    var isAwaitingRestart = false
    var activationFailure: ActivationFailure?
    var isFilterConfigured = false
    var isFilterEnabled = false
    var isAskingForFilterConsent = false
    var filterFailure: FilterFailure?

    var isCarriedByThisBuild: Bool {
        bundledVersion != nil
    }

    var isThisBuildsExtensionActivated: Bool {
        activatedVersion != nil && activatedVersion == bundledVersion
    }

    var waitsToAskForFilterConsent: Bool {
        isThisBuildsExtensionActivated && !isFilterConfigured && !isAskingForFilterConsent && filterFailure == nil && !isActivating
    }

    mutating func take(_ extensions: [ExtensionInTheSystem]) {
        let present = extensions.filter { !$0.isUninstalling }
        let enabled = present.filter(\.isEnabled)
        activatedVersion = (enabled.first { $0.bundleVersion == bundledVersion } ?? enabled.first)?.bundleVersion
        isAwaitingUserApproval = present.contains { $0.isAwaitingUserApproval }
        isSwitchedOffInSystemSettings = !present.isEmpty && !present.contains { $0.isEnabled || $0.isAwaitingUserApproval }
        hasBeenRead = true
    }
}
