// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

final class ObservationThatObservesNothing: SessionObservation {
    func start(at level: ObservationLevel) {}
    func stop() {}
    func origin(of app: String) -> Origin { Origin(signature: .developer) }
}
