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
}
