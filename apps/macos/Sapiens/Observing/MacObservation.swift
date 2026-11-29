// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

final class MacObservation: SessionObservation {
    private let focus = FocusCollector()
    private let network = NetworkCollector()
    private let monitor: EvidenceMonitor

    init(session: CoreSession) {
        monitor = EvidenceMonitor(session: session, focus: focus, network: network)
    }

    var coverage: LiveCoverage {
        monitor.coverage
    }

    func start(at level: ObservationLevel) {
        focus.start()
        monitor.start()
        if level == .full { network.start() }
    }

    func stop() {
        network.stop()
        focus.stop()
        monitor.stop()
    }

    func answerWhatTheRulesAskAboutOrigins() throws -> Bool {
        try monitor.answerWhatTheRulesAskAboutOrigins()
    }
}
