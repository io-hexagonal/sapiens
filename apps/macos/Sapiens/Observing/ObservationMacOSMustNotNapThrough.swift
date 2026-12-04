// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

final class ObservationMacOSMustNotNapThrough: SessionObservation {
    private static let whyMacOSMustNotNap = "A session is observed once a second until it ends."

    private let observation: SessionObservation
    private let observingEverySecond: WorkMacOSMustNotNapThrough

    init(_ observation: SessionObservation, observingEverySecond: WorkMacOSMustNotNapThrough = WorkMacOSMustNotNapThrough()) {
        self.observation = observation
        self.observingEverySecond = observingEverySecond
    }

    func start(at level: ObservationLevel) {
        observingEverySecond.begin(reason: Self.whyMacOSMustNotNap)
        observation.start(at: level)
    }

    func stop() {
        observation.stop()
        observingEverySecond.end()
    }

    func answerWhatTheRulesAskAboutOrigins() throws -> Bool {
        try observation.answerWhatTheRulesAskAboutOrigins()
    }
}
