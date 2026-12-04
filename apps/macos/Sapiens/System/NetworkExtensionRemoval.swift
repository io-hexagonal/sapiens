// SPDX-License-Identifier: AGPL-3.0-only
import NetworkExtension
import SystemExtensions

final class NetworkExtensionRemoval: NSObject {
    private var whenDone: ((_ failure: String?) -> Void)?

    func remove(then whenDone: @escaping (_ failure: String?) -> Void) {
        self.whenDone?(Self.askedAgainBeforeMacOSAnswered)
        self.whenDone = whenDone
        let filter = NEFilterManager.shared()
        filter.loadFromPreferences { failureToLoad in
            if let failureToLoad { return self.finishOnTheMainQueue(failure: failureToLoad.localizedDescription) }
            let hasNoFilterToRemove = filter.providerConfiguration == nil
            if hasNoFilterToRemove { return DispatchQueue.main.async { self.deactivateTheExtension() } }
            filter.removeFromPreferences { failureToRemove in
                if let failureToRemove { return self.finishOnTheMainQueue(failure: failureToRemove.localizedDescription) }
                DispatchQueue.main.async { self.deactivateTheExtension() }
            }
        }
    }

    private static let askedAgainBeforeMacOSAnswered = "It was asked again before macOS answered."

    private func finishOnTheMainQueue(failure: String) {
        DispatchQueue.main.async { self.finish(failure: failure) }
    }

    private func deactivateTheExtension() {
        let request = OSSystemExtensionRequest.deactivationRequest(forExtensionWithIdentifier: NetworkIPC.extensionBundleID,
                                                                   queue: .main)
        request.delegate = self
        OSSystemExtensionManager.shared.submitRequest(request)
    }

    private func finish(failure: String?) {
        let whenDone = self.whenDone
        self.whenDone = nil
        whenDone?(failure)
    }
}

extension NetworkExtensionRemoval: OSSystemExtensionRequestDelegate {
    func request(_ request: OSSystemExtensionRequest, actionForReplacingExtension existing: OSSystemExtensionProperties,
                 withExtension ext: OSSystemExtensionProperties) -> OSSystemExtensionRequest.ReplacementAction {
        .cancel
    }

    func requestNeedsUserApproval(_ request: OSSystemExtensionRequest) {}

    func request(_ request: OSSystemExtensionRequest, didFinishWithResult result: OSSystemExtensionRequest.Result) {
        finish(failure: nil)
    }

    func request(_ request: OSSystemExtensionRequest, didFailWithError error: Error) {
        let wasNeverInstalled = (error as? OSSystemExtensionError)?.code == .extensionNotFound
        finish(failure: wasNeverInstalled ? nil : error.localizedDescription)
    }
}
