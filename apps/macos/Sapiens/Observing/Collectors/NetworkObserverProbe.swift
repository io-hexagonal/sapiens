// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

final class NetworkObserverProbe {
    private(set) var hasSeenAConnection = false

    private lazy var registration = NetworkObserverRegistration { [weak self] _ in self?.hasSeenAConnection = true }

    func start() {
        hasSeenAConnection = false
        registration.start()
    }

    func stop() {
        registration.stop()
    }
}
