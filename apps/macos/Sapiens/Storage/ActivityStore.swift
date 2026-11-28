// SPDX-License-Identifier: AGPL-3.0-only
import Foundation
import Observation

@Observable
final class ActivityStore {
    var sessions: [SessionPeriod] = []
    var segments: [ActivitySegment] = []
    var inputSamples: [InputSample] = []
    var deviceUsage: [DeviceUsage] = []
    var networkConnections: [NetworkConnection] = []

    static let directory: URL = {
        let files = FileManager.default
        let base = files.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
        let dir = base.appendingPathComponent("Sapiens", isDirectory: true)
        try? files.createDirectory(at: dir, withIntermediateDirectories: true)
        return dir
    }()

    private static let secondsBetweenAutosaves: TimeInterval = 15

    @ObservationIgnored private let fileURL = ActivityStore.directory.appendingPathComponent("store.json")
    @ObservationIgnored private var autosaveTimer: Timer?

    private struct Snapshot: Codable {
        var sessions: [SessionPeriod]
        var segments: [ActivitySegment]
        var inputSamples: [InputSample]
        var deviceUsage: [DeviceUsage]
        var networkConnections: [NetworkConnection]
    }

    init() {
        load()
        autosaveTimer = Timer.repeating(every: Self.secondsBetweenAutosaves) { [weak self] in self?.save() }
    }

    func save() {
        let snapshot = Snapshot(sessions: sessions, segments: segments, inputSamples: inputSamples,
                                deviceUsage: deviceUsage, networkConnections: networkConnections)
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
        deviceUsage = snapshot.deviceUsage
        networkConnections = snapshot.networkConnections
    }

    func clearAll() {
        sessions = []
        segments = []
        inputSamples = []
        deviceUsage = []
        networkConnections = []
        save()
    }
}
