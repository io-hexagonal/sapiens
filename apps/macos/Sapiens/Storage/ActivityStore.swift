// SPDX-License-Identifier: AGPL-3.0-only
import Foundation
import Observation

/// Everything the app has captured. Kept in memory and written to one JSON file.
/// Prototype storage: swap for SQLite or a server sync later.
@Observable
final class ActivityStore {
    var sessions: [WorkSession] = []
    var segments: [ActivitySegment] = []
    var inputSamples: [InputSample] = []
    var screenshots: [Screenshot] = []
    var recordings: [Recording] = []
    var deviceUsage: [DeviceUsage] = []
    var networkConnections: [NetworkConnection] = []

    /// ~/Library/Application Support/Sapiens
    static let directory: URL = {
        let files = FileManager.default
        let base = files.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
        let dir = base.appendingPathComponent("Sapiens", isDirectory: true)
        // The app was called TimeTracker before it was released. Carry that data over once.
        let former = base.appendingPathComponent("TimeTracker", isDirectory: true)
        if !files.fileExists(atPath: dir.path), files.fileExists(atPath: former.path) {
            try? files.moveItem(at: former, to: dir)
        }
        try? files.createDirectory(at: dir, withIntermediateDirectories: true)
        return dir
    }()

    /// Screenshots and recordings.
    static let mediaDirectory: URL = {
        let dir = directory.appendingPathComponent("Media", isDirectory: true)
        try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        return dir
    }()

    @ObservationIgnored private let fileURL = ActivityStore.directory.appendingPathComponent("store.json")
    @ObservationIgnored private var autosaveTimer: Timer?

    private struct Snapshot: Codable {
        var sessions: [WorkSession]
        var segments: [ActivitySegment]
        var inputSamples: [InputSample]
        var screenshots: [Screenshot]
        var recordings: [Recording]
        var deviceUsage: [DeviceUsage]
        /// Optional so store files written before network tracking still load.
        var networkConnections: [NetworkConnection]?
    }

    init() {
        load()
        autosaveTimer = Timer.repeating(every: 15) { [weak self] in self?.save() }
    }

    func mediaURL(_ fileName: String) -> URL {
        ActivityStore.mediaDirectory.appendingPathComponent(fileName)
    }

    func save() {
        let snapshot = Snapshot(sessions: sessions, segments: segments, inputSamples: inputSamples,
                                screenshots: screenshots, recordings: recordings, deviceUsage: deviceUsage,
                                networkConnections: networkConnections)
        do {
            try JSONEncoder().encode(snapshot).write(to: fileURL, options: .atomic)
        } catch {
            NSLog("Sapiens: save failed: \(error)")
        }
    }

    private func load() {
        guard let data = try? Data(contentsOf: fileURL),
              let snapshot = try? JSONDecoder().decode(Snapshot.self, from: data) else { return }
        sessions = snapshot.sessions
        segments = snapshot.segments
        inputSamples = snapshot.inputSamples
        screenshots = snapshot.screenshots
        recordings = snapshot.recordings
        deviceUsage = snapshot.deviceUsage
        networkConnections = snapshot.networkConnections ?? []
    }

    /// Deletes all captured data, including media files.
    func clearAll() {
        sessions = []
        segments = []
        inputSamples = []
        screenshots = []
        recordings = []
        deviceUsage = []
        networkConnections = []
        let files = (try? FileManager.default.contentsOfDirectory(at: ActivityStore.mediaDirectory, includingPropertiesForKeys: nil)) ?? []
        files.forEach { try? FileManager.default.removeItem(at: $0) }
        save()
    }
}
