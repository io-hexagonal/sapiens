// SPDX-License-Identifier: AGPL-3.0-only
import AppKit
import Observation

protocol Collector: AnyObject {
    func start()
    func stop()
}

@Observable
final class SessionEngine {
    let store = ActivityStore()
    let settings = SessionSettings()
    let permissions = Permissions()

    private(set) var isSessionRunning = false

    @ObservationIgnored let network: NetworkCollector
    @ObservationIgnored let activity: ActivityCollector
    @ObservationIgnored let evidence: EvidenceMonitor
    @ObservationIgnored private let session = CoreSession()
    @ObservationIgnored private var collectors: [Collector] = []
    @ObservationIgnored private var terminationObserver: NSObjectProtocol?

    init() {
        network = NetworkCollector(store: store)
        activity = ActivityCollector(store: store, settings: settings)
        evidence = EvidenceMonitor(session: session, activity: activity, network: network)
        collectors = [
            activity,
            InputActivityCollector(store: store),
            MediaDeviceCollector(store: store),
            network,
            evidence,
        ]
        closeRecordsLeftOpenByAnUnexpectedQuit()
        terminationObserver = NotificationCenter.default.addObserver(
            forName: NSApplication.willTerminateNotification, object: nil, queue: .main
        ) { [weak self] _ in
            self?.endSession()
            self?.store.save()
        }
    }

    func beginSession() {
        guard !isSessionRunning else { return }
        permissions.refresh()
        store.sessions.append(SessionPeriod(start: Date()))
        session.reset()
        collectors.forEach { $0.start() }
        isSessionRunning = true
    }

    func endSession() {
        guard isSessionRunning else { return }
        collectors.forEach { $0.stop() }
        if let index = store.sessions.indices.last, store.sessions[index].end == nil {
            store.sessions[index].end = Date()
        }
        isSessionRunning = false
        store.save()
    }

    func beginOrEndSession() {
        isSessionRunning ? endSession() : beginSession()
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
