// SPDX-License-Identifier: AGPL-3.0-only
import Foundation
import NetworkExtension
import Observation
import SystemExtensions

@Observable
final class NetworkExtensionSetup: NSObject {
    private static let folderOfTheEmbeddedExtensions = "Contents/Library/SystemExtensions"
    private static let nameOfTheFilterInSystemSettings = "Sapiens"

    private(set) var facts = NetworkExtensionFacts(bundledVersion: NetworkExtensionSetup.bundledVersion)

    @ObservationIgnored private var activation: OSSystemExtensionRequest?
    @ObservationIgnored private var deactivation: OSSystemExtensionRequest?
    @ObservationIgnored private var isReading = false

    private static var bundledVersion: String? {
        let embedded = Bundle.main.bundleURL.appendingPathComponent(folderOfTheEmbeddedExtensions)
            .appendingPathComponent("\(NetworkIPC.extensionBundleID).systemextension")
        return Bundle(url: embedded)?.object(forInfoDictionaryKey: kCFBundleVersionKey as String) as? String
    }

    func read() {
        guard !isReading, activation == nil, deactivation == nil else { return }
        isReading = true
        readTheFilter { [weak self] in
            guard let self else { return }
            let properties = OSSystemExtensionRequest.propertiesRequest(forExtensionWithIdentifier: NetworkIPC.extensionBundleID, queue: .main)
            properties.delegate = self
            OSSystemExtensionManager.shared.submitRequest(properties)
        }
    }

    private func readTheFilter(then next: @escaping () -> Void = {}) {
        let manager = NEFilterManager.shared()
        manager.loadFromPreferences { [weak self] _ in
            DispatchQueue.main.async {
                self?.update {
                    $0.isFilterConfigured = manager.providerConfiguration != nil
                    $0.isFilterEnabled = manager.isEnabled
                }
                next()
            }
        }
    }

    func setUp() {
        update {
            $0.activationFailure = nil
            $0.filterFailure = nil
            $0.isActivating = true
        }
        let request = OSSystemExtensionRequest.activationRequest(forExtensionWithIdentifier: NetworkIPC.extensionBundleID, queue: .main)
        request.delegate = self
        activation = request
        OSSystemExtensionManager.shared.submitRequest(request)
    }

    func turnOnTheFilter() {
        update {
            $0.filterFailure = nil
            $0.isAskingForFilterConsent = true
        }
        let manager = NEFilterManager.shared()
        manager.loadFromPreferences { [weak self] error in
            DispatchQueue.main.async {
                if let error { return self?.filterFinished(with: error) ?? () }
                if manager.providerConfiguration == nil {
                    let configuration = NEFilterProviderConfiguration()
                    configuration.filterSockets = true
                    configuration.filterPackets = false
                    manager.providerConfiguration = configuration
                    manager.localizedDescription = Self.nameOfTheFilterInSystemSettings
                }
                manager.isEnabled = true
                manager.saveToPreferences { error in
                    DispatchQueue.main.async { self?.filterFinished(with: error) }
                }
            }
        }
    }

    func remove() {
        let manager = NEFilterManager.shared()
        manager.loadFromPreferences { [weak self] _ in
            manager.removeFromPreferences { _ in
                DispatchQueue.main.async {
                    guard let self else { return }
                    let request = OSSystemExtensionRequest.deactivationRequest(forExtensionWithIdentifier: NetworkIPC.extensionBundleID,
                                                                               queue: .main)
                    request.delegate = self
                    self.deactivation = request
                    OSSystemExtensionManager.shared.submitRequest(request)
                }
            }
        }
    }

    private func update(_ change: (inout NetworkExtensionFacts) -> Void) {
        var changed = facts
        change(&changed)
        if changed != facts { facts = changed }
    }

    private func filterFinished(with error: Error?) {
        update {
            $0.isAskingForFilterConsent = false
            $0.filterFailure = error.map(Self.filterFailure(of:))
        }
        readTheFilter()
    }

    private func activationFinished(isAwaitingRestart: Bool) {
        activation = nil
        update {
            $0.isActivating = false
            $0.isAwaitingUserApproval = false
            $0.isSwitchedOffInSystemSettings = false
            $0.isAwaitingRestart = isAwaitingRestart
            if !isAwaitingRestart { $0.activatedVersion = $0.bundledVersion }
        }
        if !isAwaitingRestart { turnOnTheFilter() }
    }

    private static func filterFailure(of error: Error) -> NetworkExtensionFacts.FilterFailure {
        let error = error as NSError
        let isTheCandidatesRefusal = error.domain == NEFilterErrorDomain
            && error.code == NEFilterManagerError.configurationPermissionDenied.rawValue
        return isTheCandidatesRefusal ? .permissionDenied : .other(systemError(error))
    }

    private static func activationFailure(of error: Error) -> NetworkExtensionFacts.ActivationFailure {
        let reason: NetworkExtensionFacts.ActivationFailure.Reason = switch (error as? OSSystemExtensionError)?.code {
        case .unsupportedParentBundleLocation: .unsupportedParentBundleLocation
        case .missingEntitlement: .missingEntitlement
        case .codeSignatureInvalid: .codeSignatureInvalid
        case .validationFailed: .validationFailed
        case .forbiddenBySystemPolicy: .forbiddenBySystemPolicy
        default: .other
        }
        return NetworkExtensionFacts.ActivationFailure(reason: reason, error: systemError(error as NSError))
    }

    private static func systemError(_ error: NSError) -> NetworkExtensionFacts.SystemError {
        NetworkExtensionFacts.SystemError(domain: error.domain, code: error.code)
    }
}

extension NetworkExtensionSetup: OSSystemExtensionRequestDelegate {
    func request(_ request: OSSystemExtensionRequest, actionForReplacingExtension existing: OSSystemExtensionProperties,
                 withExtension ext: OSSystemExtensionProperties) -> OSSystemExtensionRequest.ReplacementAction {
        let isThisBuildsExtensionAlreadyActive = existing.bundleVersion == ext.bundleVersion
            && existing.bundleShortVersion == ext.bundleShortVersion
        return isThisBuildsExtensionAlreadyActive ? .cancel : .replace
    }

    func requestNeedsUserApproval(_ request: OSSystemExtensionRequest) {
        update { $0.isAwaitingUserApproval = true }
    }

    func request(_ request: OSSystemExtensionRequest, foundProperties properties: [OSSystemExtensionProperties]) {
        let present = properties.filter { !$0.isUninstalling }
        update {
            $0.activatedVersion = present.first { $0.isEnabled }?.bundleVersion
            $0.isAwaitingUserApproval = present.contains { $0.isAwaitingUserApproval }
            $0.isSwitchedOffInSystemSettings = !present.isEmpty && !present.contains { $0.isEnabled || $0.isAwaitingUserApproval }
            $0.hasBeenRead = true
        }
        isReading = false
    }

    func request(_ request: OSSystemExtensionRequest, didFinishWithResult result: OSSystemExtensionRequest.Result) {
        if request === activation {
            activationFinished(isAwaitingRestart: result == .willCompleteAfterReboot)
        } else if request === deactivation {
            deactivation = nil
            update { $0.activatedVersion = nil }
        }
    }

    func request(_ request: OSSystemExtensionRequest, didFailWithError error: Error) {
        if request === activation {
            let isOurOwnRefusalToReplaceThisBuildsExtension = (error as? OSSystemExtensionError)?.code == .requestCanceled
            if isOurOwnRefusalToReplaceThisBuildsExtension { return activationFinished(isAwaitingRestart: false) }
            activation = nil
            update {
                $0.isActivating = false
                $0.activationFailure = Self.activationFailure(of: error)
            }
        } else if request === deactivation {
            deactivation = nil
        } else {
            update { $0.hasBeenRead = true }
            isReading = false
        }
    }
}
