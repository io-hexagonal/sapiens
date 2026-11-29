// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

final class MacObservation: SessionObservation {
    let network = NetworkCollector()
    let evidence: EvidenceMonitor

    private let collectors: [Collector]

    init(session: CoreSession) {
        let focus = FocusCollector()
        evidence = EvidenceMonitor(session: session, focus: focus, network: network)
        collectors = [focus, evidence]
    }

    func start() {
        collectors.forEach { $0.start() }
    }

    func stop() {
        collectors.forEach { $0.stop() }
    }

    func origin(of app: String) -> Origin {
        evidence.origin(of: app)
    }
}
