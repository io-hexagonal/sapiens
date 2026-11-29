// SPDX-License-Identifier: AGPL-3.0-only
#if DEBUG
import Foundation

final class ObservationThatObservesNothing: SessionObservation {
    func start(at level: ObservationLevel) {}
    func stop() {}
    func answerWhatTheRulesAskAboutOrigins() -> Bool { false }
}
#endif
