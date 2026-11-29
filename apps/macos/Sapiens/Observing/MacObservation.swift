// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

final class MacObservation: SessionObservation {
    private let monitor: EvidenceMonitor

    private let network = NetworkCollector()
    private let collectors: [Collector]

    init(session: CoreSession) {
        let focus = FocusCollector()
        monitor = EvidenceMonitor(session: session, focus: focus, network: network)
        collectors = [focus, monitor]
    }

    var coverage: LiveCoverage {
        monitor.coverage
    }

    func start(at level: ObservationLevel) {
        collectors.forEach { $0.start() }
        if level == .full { network.start() }
    }

    func stop() {
        network.stop()
        collectors.forEach { $0.stop() }
    }

    func answerWhatTheRulesAskAboutOrigins() throws -> Bool {
        try monitor.answerWhatTheRulesAskAboutOrigins()
    }
}
