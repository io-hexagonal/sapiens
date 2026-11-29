// SPDX-License-Identifier: AGPL-3.0-only
import AppKit

struct RemovalFromThisMac: RemovingFromTheMac {
    private let networkObserver = NetworkObserverRemoval()

    func removeTheNetworkObserver(then whenDone: @escaping (_ failure: String?) -> Void) {
        networkObserver.remove(then: whenDone)
    }

    func moveTheAppToTheBin(then whenDone: @escaping (_ failure: String?) -> Void) {
        NSWorkspace.shared.recycle([Bundle.main.bundleURL]) { _, error in
            DispatchQueue.main.async { whenDone(error?.localizedDescription) }
        }
    }

    func quit() {
        NSApp.terminate(nil)
    }
}
