// SPDX-License-Identifier: AGPL-3.0-only
import AppKit
import Observation

/// A source of tracking data. Each collector writes its own records into the store.
protocol Collector: AnyObject {
    func start()
    func stop()
}

/// Owns the collectors and the clock-in / clock-out state.
/// Nothing is captured unless the user is clocked in.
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
    @ObservationIgnored private var collectors: [Collector] = []
    @ObservationIgnored private var terminationObserver: NSObjectProtocol?

    init() {
        screenshots = ScreenshotCollector(store: store, settings: settings)
        network = NetworkCollector(store: store)
        activity = ActivityCollector(store: store, settings: settings)
        evidence = EvidenceMonitor(activity: activity, network: network)
        collectors = [
            activity,                                                   // apps, window titles, URLs, idle
            InputActivityCollector(store: store),                       // mouse and keyboard counts
            screenshots,                                                // stills of every display
            ScreenRecordingCollector(store: store, settings: settings), // continuous video (optional)
            MediaDeviceCollector(store: store),                         // microphone and camera status
            network,                                                    // connections per app (system extension)
            evidence,                                                   // asks the core to judge the evidence per app
        ]
        closeDanglingRecords()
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

    /// If the app quit unexpectedly, records can be left open. Close them at their start time.
    private func closeDanglingRecords() {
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
