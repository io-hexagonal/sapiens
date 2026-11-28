// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum NetworkObserverObstacle: Equatable {
    case notInApplications, translocated
    case notPermittedOnThisMac(domain: String, code: Int)
    case unexpected(domain: String, code: Int)
}

enum NetworkObserverState: Equatable {
    case checking, notSetUp, awaitingApproval, awaitingFilterConsent, on, switchedOff, refused, awaitingRestart
    case cannotBeSetUp(NetworkObserverObstacle)

    init(facts: NetworkExtensionFacts, isInTheApplicationsFolder: Bool, isTranslocated: Bool) {
        if isTranslocated {
            self = .cannotBeSetUp(.translocated)
        } else if !isInTheApplicationsFolder {
            self = .cannotBeSetUp(.notInApplications)
        } else if let failure = facts.activationFailure {
            self = .cannotBeSetUp(Self.obstacle(after: failure))
        } else if facts.isAwaitingRestart {
            self = .awaitingRestart
        } else if !facts.hasBeenRead || facts.isActivating {
            self = .checking
        } else if facts.isAwaitingUserApproval {
            self = .awaitingApproval
        } else if facts.isAskingForFilterConsent {
            self = .awaitingFilterConsent
        } else if let failure = facts.filterFailure {
            self = Self.state(after: failure)
        } else {
            self = Self.state(of: facts)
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
        let isThisBuildsExtensionActivated = facts.activatedVersion != nil && facts.activatedVersion == facts.bundledVersion
        if facts.isSwitchedOffInSystemSettings { return .switchedOff }
        guard isThisBuildsExtensionActivated, facts.isFilterConfigured else { return .notSetUp }
        return facts.isFilterEnabled ? .on : .switchedOff
    }
}
