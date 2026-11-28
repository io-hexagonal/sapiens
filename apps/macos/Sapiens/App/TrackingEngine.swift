// SPDX-License-Identifier: AGPL-3.0-only
import AppKit
import Observation

protocol Collector: AnyObject {
    func start()
    func stop()
}

@Observable
final class TrackingEngine {
    let store = ActivityStore()
    let settings = TrackingSettings()
    let permissions = Permissions()

    private(set) var isTracking = false

    @ObservationIgnored let screenshots: ScreenshotCollector
    @ObservationIgnored let network: NetworkCollector
    @ObservationIgnored let activity: ActivityCollector
    @ObservationIgnored let evidence: EvidenceMonitor
    @ObservationIgnored private let session = CoreSession()
    @ObservationIgnored private var collectors: [Collector] = []
    @ObservationIgnored private var terminationObserver: NSObjectProtocol?

    init() {
        screenshots = ScreenshotCollector(store: store, settings: settings)
        network = NetworkCollector(store: store)
        activity = ActivityCollector(store: store, settings: settings)
        evidence = EvidenceMonitor(session: session, activity: activity, network: network)
        collectors = [
            activity,
            InputActivityCollector(store: store),
            screenshots,
            ScreenRecordingCollector(store: store, settings: settings),
            MediaDeviceCollector(store: store),
            network,
            evidence,
        ]
        closeRecordsLeftOpenByAnUnexpectedQuit()
        terminationObserver = NotificationCenter.default.addObserver(
            forName: NSApplication.willTerminateNotification, object: nil, queue: .main
        ) { [weak self] _ in
            self?.clockOut()
            self?.store.save()
        }
    }

    func clockIn() {
        guard !isTracking else { return }
        permissions.refresh()
        store.sessions.append(WorkSession(start: Date()))
        session.reset()
        collectors.forEach { $0.start() }
        isTracking = true
    }

    func clockOut() {
        guard isTracking else { return }
        collectors.forEach { $0.stop() }
        if let index = store.sessions.indices.last, store.sessions[index].end == nil {
            store.sessions[index].end = Date()
        }
        isTracking = false
        store.save()
    }

    func toggle() {
        isTracking ? clockOut() : clockIn()
    }

    private func closeRecordsLeftOpenByAnUnexpectedQuit() {
        for index in store.sessions.indices where store.sessions[index].end == nil {
            let lastActivity = store.segments.last(where: { $0.start >= store.sessions[index].start })?.end
            store.sessions[index].end = lastActivity ?? store.sessions[index].start
        }
        for index in store.recordings.indices where store.recordings[index].end == nil {
            store.recordings[index].end = store.recordings[index].start
        }
        for index in store.deviceUsage.indices where store.deviceUsage[index].end == nil {
            store.deviceUsage[index].end = store.deviceUsage[index].start
        }
    }
}
