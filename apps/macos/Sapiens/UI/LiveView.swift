// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

/// Every tracked data point, whether it is being captured right now, and its current value.
struct LiveView: View {
    @Environment(TrackingEngine.self) private var engine
    @Environment(ActivityStore.self) private var store
    @Environment(TrackingSettings.self) private var settings
    @Environment(Permissions.self) private var permissions

    enum Status {
        case tracking, clockedOut, disabled, needs(String)

        var label: String {
            switch self {
            case .tracking: "Tracking"
            case .clockedOut: "Off (clocked out)"
            case .disabled: "Off in Settings"
            case .needs(let permission): "Needs \(permission)"
            }
        }

        var color: Color {
            switch self {
            case .tracking: .green
            case .clockedOut, .disabled: .secondary
            case .needs: .orange
            }
        }
    }

    struct Row: Identifiable {
        let name: String
        let status: Status
        let value: String
        var id: String { name }
    }

    var body: some View {
        TimelineView(.periodic(from: .now, by: 1)) { context in
            Table(rows(now: context.date)) {
                TableColumn("Data") { Text($0.name) }
                    .width(min: 180, ideal: 230)
                TableColumn("Status") { row in
                    HStack(spacing: 6) {
                        Circle().fill(row.status.color).frame(width: 8, height: 8)
                        Text(row.status.label)
                    }
                }
                .width(min: 130, ideal: 160)
                TableColumn("Right now") { Text($0.value).lineLimit(1).foregroundStyle(.secondary) }
            }
        }
        .onAppear { permissions.refresh() }
    }

    private func rows(now: Date) -> [Row] {
        let on = engine.isTracking
        // The open segment, unless it has gone stale (e.g. this dashboard is in front).
        let current = on ? store.segments.last.flatMap { now.timeIntervalSince($0.end) < 3 ? $0 : nil } : nil
        let sample = on ? store.inputSamples.last : nil
        let waiting = "Waiting for the first sample…"
        let ownApp = "Sapiens is in front (not recorded)"

        func status(needs permission: String? = nil, granted: Bool = true) -> Status {
            guard on else { return .clockedOut }
            if let permission, !granted { return .needs(permission) }
            return .tracking
        }
        func live(_ value: @autoclosure () -> String) -> String { on ? value() : "—" }

        let idleSeconds = IdleMonitor.secondsSinceLastInput
        let audio = on ? MediaDeviceCollector.audioActivity() : (recording: [], playing: [])
        let shots = store.todayScreenshots
        let recordingStatus: Status = !settings.recordingEnabled ? .disabled
            : status(needs: "Screen Recording", granted: permissions.screenRecording)

        return [
            Row(name: "Application in use", status: status(),
                value: live(current.map(\.appName) ?? ownApp)),
            Row(name: "Detected by", status: status(),
                value: live(engine.activity.detectionSummary)),
            Row(name: "Website / URL", status: status(needs: "Accessibility", granted: permissions.accessibility),
                value: live(current?.url ?? "No browser page in front")),
            Row(name: "Active window title", status: status(needs: "Accessibility", granted: permissions.accessibility),
                value: live(current.map { $0.windowTitle.isEmpty ? "(no title)" : $0.windowTitle } ?? ownApp)),
            Row(name: "Time in this application", status: status(),
                value: live(current.map { Format.duration($0.duration) } ?? "—")),
            Row(name: "Mouse activity", status: status(),
                value: live(sample.map { "\($0.mouseClicks) clicks, \($0.mouseMoves) moves, \($0.scrolls) scrolls in the last \(Int($0.seconds)) s" } ?? waiting)),
            Row(name: "Keyboard activity", status: status(),
                value: live(sample.map { "\($0.keyPresses) key presses in the last \(Int($0.seconds)) s" } ?? waiting)),
            Row(name: "Idle time", status: status(),
                value: live(idleSeconds >= settings.idleThreshold
                            ? "Idle for \(Format.duration(idleSeconds))"
                            : "Active (last input \(Int(idleSeconds)) s ago, idle after \(Format.duration(settings.idleThreshold)))")),
            Row(name: "Screenshots", status: status(needs: "Screen Recording", granted: permissions.screenRecording),
                value: live("\(shots.count) today, last at \(shots.last.map { Format.time($0.takenAt) } ?? "—"), every \(Format.duration(settings.screenshotInterval))\(settings.eventScreenshots ? " and on app change or typing" : "")")),
            Row(name: "Multiple monitors", status: status(needs: "Screen Recording", granted: permissions.screenRecording),
                value: live("\(NSScreen.screens.count) display(s) connected")),
            Row(name: "Continuous screen recording", status: recordingStatus,
                value: live(store.recordings.last?.end == nil && !store.recordings.isEmpty ? "Recording" : "Not recording")),
            Row(name: "Microphone status", status: status(),
                value: live(audio.recording.isEmpty ? "Not in use" : "In use by " + audio.recording.joined(separator: ", "))),
            Row(name: "Audio playing", status: status(),
                value: live(audio.playing.isEmpty ? "Nothing playing" : audio.playing.joined(separator: ", "))),
            Row(name: "Camera status", status: status(),
                value: live(MediaDeviceCollector.cameraInUse ? "In use" : "Not in use")),
        ]
    }
}
