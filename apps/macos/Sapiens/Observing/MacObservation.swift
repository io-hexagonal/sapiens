// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

final class MacObservation: SessionObservation {
    private let focus = FocusCollector()
    private let filter: ContentFilterSwitch
    private let network: NetworkCollector
    private let monitor: EvidenceMonitor

    init(session: CoreSession) {
        let filter = ContentFilterSwitch()
        self.filter = filter
        network = NetworkCollector(isTheFilterOn: { filter.isOn })
        monitor = EvidenceMonitor(session: session, focus: focus, network: network)
    }

    var coverage: LiveCoverage {
        monitor.coverage
    }

    func start(at level: ObservationLevel) {
        focus.start()
        monitor.start()
        if level == .full {
            filter.startReading()
            network.start()
        }
    }

    func stop() {
        network.stop()
        filter.stopReading()
        focus.stop()
        monitor.stop()
    }

    func answerWhatTheRulesAskAboutOrigins() throws -> Bool {
        try monitor.answerWhatTheRulesAskAboutOrigins()
    }
}
