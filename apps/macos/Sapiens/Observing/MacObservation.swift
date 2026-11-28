// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

final class MacObservation: SessionObservation {
    let store = ActivityStore()
    let settings = SessionSettings()
    let permissions = Permissions()
    let network: NetworkCollector
    let activity: ActivityCollector
    let evidence: EvidenceMonitor

    private let collectors: [Collector]

    init(session: CoreSession) {
        network = NetworkCollector(store: store)
        activity = ActivityCollector(store: store, settings: settings)
        evidence = EvidenceMonitor(session: session, activity: activity, network: network)
        collectors = [activity, InputActivityCollector(store: store), MediaDeviceCollector(store: store), evidence]
        closeRecordsLeftOpenByAnUnexpectedQuit()
    }

    func start() {
        permissions.refresh()
        store.sessions.append(SessionPeriod(start: Date()))
        collectors.forEach { $0.start() }
    }

    func stop() {
        collectors.forEach { $0.stop() }
        if let index = store.sessions.indices.last, store.sessions[index].end == nil {
            store.sessions[index].end = Date()
        }
        store.save()
    }

    func origin(of app: String) -> Provenance {
        evidence.origin(of: app)
    }

    private func closeRecordsLeftOpenByAnUnexpectedQuit() {
        for index in store.sessions.indices where store.sessions[index].end == nil {
            let lastActivity = store.segments.last(where: { $0.start >= store.sessions[index].start })?.end
            store.sessions[index].end = lastActivity ?? store.sessions[index].start
        }
        for index in store.deviceUsage.indices where store.deviceUsage[index].end == nil {
            store.deviceUsage[index].end = store.deviceUsage[index].start
        }
    }
}
