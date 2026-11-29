// SPDX-License-Identifier: AGPL-3.0-only
import NetworkExtension
import SystemExtensions

final class NetworkObserverRemoval: NSObject {
    private var whenDone: ((_ failure: String?) -> Void)?

    func remove(then whenDone: @escaping (_ failure: String?) -> Void) {
        self.whenDone = whenDone
        let filter = NEFilterManager.shared()
        filter.loadFromPreferences { _ in
            filter.removeFromPreferences { _ in
                DispatchQueue.main.async { self.deactivateTheExtension() }
            }
        }
    }

    private func deactivateTheExtension() {
        let request = OSSystemExtensionRequest.deactivationRequest(forExtensionWithIdentifier: NetworkIPC.extensionBundleID,
                                                                   queue: .main)
        request.delegate = self
        OSSystemExtensionManager.shared.submitRequest(request)
    }

    private func finish(failure: String?) {
        whenDone?(failure)
        whenDone = nil
    }
}

extension NetworkObserverRemoval: OSSystemExtensionRequestDelegate {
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
