// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum NetworkObserverObstacle: Equatable {
    case notInThisBuild
    case notInApplications, inAReadOnlyPlace
    case notPermittedOnThisMac(domain: String, code: Int)
    case unexpected(domain: String, code: Int)
}

enum NetworkObserverState: Equatable {
    case checking, notSetUp, awaitingApproval, awaitingFilterConsent, on, extensionSwitchedOff, filterSwitchedOff, refused, awaitingRestart
    case cannotBeSetUp(NetworkObserverObstacle)

    init(facts: NetworkExtensionFacts, isInTheApplicationsFolder: Bool, isInAReadOnlyPlace: Bool) {
        if !facts.isCarriedByThisBuild {
            self = .cannotBeSetUp(.notInThisBuild)
        } else if isInAReadOnlyPlace {
            self = .cannotBeSetUp(.inAReadOnlyPlace)
        } else if !isInTheApplicationsFolder {
            self = .cannotBeSetUp(.notInApplications)
        } else if let failure = facts.activationFailure {
            self = .cannotBeSetUp(Self.obstacle(after: failure))
        } else if facts.isAwaitingRestart {
            self = .awaitingRestart
        } else if facts.isAwaitingUserApproval {
            self = .awaitingApproval
        } else if !facts.hasBeenRead || facts.isActivating {
            self = .checking
        } else if facts.isAskingForFilterConsent {
            self = .awaitingFilterConsent
        } else if let failure = facts.filterFailure {
            self = Self.state(after: failure)
        } else {
            self = Self.state(of: facts)
        }
    }

    var waitsForTheCandidate: Bool {
        switch self {
        case .notSetUp, .awaitingApproval, .awaitingFilterConsent, .extensionSwitchedOff, .filterSwitchedOff, .refused, .awaitingRestart,
             .cannotBeSetUp(.notInApplications), .cannotBeSetUp(.inAReadOnlyPlace):
            true
        case .checking, .on, .cannotBeSetUp(.notInThisBuild), .cannotBeSetUp(.notPermittedOnThisMac), .cannotBeSetUp(.unexpected):
            false
        }
    }

    private static func obstacle(after failure: NetworkExtensionFacts.ActivationFailure) -> NetworkObserverObstacle {
        switch failure.reason {
        case .unsupportedParentBundleLocation: .notInApplications
        case .missingEntitlement, .codeSignatureInvalid, .validationFailed, .forbiddenBySystemPolicy:
            .notPermittedOnThisMac(domain: failure.error.domain, code: failure.error.code)
        case .other: .unexpected(domain: failure.error.domain, code: failure.error.code)
        }
    }

    private static func state(after failure: NetworkExtensionFacts.FilterFailure) -> NetworkObserverState {
        switch failure {
        case .permissionDenied: .refused
        case .other(let error): .cannotBeSetUp(.unexpected(domain: error.domain, code: error.code))
        }
    }

    private static func state(of facts: NetworkExtensionFacts) -> NetworkObserverState {
        if facts.isSwitchedOffInSystemSettings { return .extensionSwitchedOff }
        guard facts.isThisBuildsExtensionActivated else { return .notSetUp }
        guard facts.isFilterConfigured else { return .awaitingFilterConsent }
        return facts.isFilterEnabled ? .on : .filterSwitchedOff
    }
}
