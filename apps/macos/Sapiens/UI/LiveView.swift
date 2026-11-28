// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct LiveView: View {
    @Environment(SessionEngine.self) private var engine
    @Environment(ActivityStore.self) private var store
    @Environment(SessionSettings.self) private var settings
    @Environment(ActivityCollector.self) private var activity

    enum Status {
        case observing, noSession

        var label: String {
            switch self {
            case .observing: "Observing"
            case .noSession: "Off (no session running)"
            }
        }

        var color: Color {
            switch self {
            case .observing: .green
            case .noSession: .secondary
            }
        }
    }

    struct Row: Identifiable {
        let name: String
        let value: String
        var id: String { name }
    }

    var body: some View {
        TimelineView(.periodic(from: .now, by: 1)) { context in
            let status: Status = engine.isSessionRunning ? .observing : .noSession
            Table(rows(now: context.date)) {
                TableColumn("Data") { Text($0.name) }
                    .width(min: 180, ideal: 230)
                TableColumn("Status") { _ in
                    HStack(spacing: 6) {
                        Circle().fill(status.color).frame(width: 8, height: 8)
                        Text(status.label)
                    }
                }
                .width(min: 130, ideal: 160)
                TableColumn("Right now") { Text($0.value).lineLimit(1).foregroundStyle(.secondary) }
            }
        }
    }

    private func rows(now: Date) -> [Row] {
        let on = engine.isSessionRunning
        let secondsBeforeTheOpenSegmentCountsAsStale: TimeInterval = 3
        let current = on ? store.segments.last.flatMap {
            now.timeIntervalSince($0.end) < secondsBeforeTheOpenSegmentCountsAsStale ? $0 : nil
        } : nil
        let sample = on ? store.inputSamples.last : nil
        let waiting = "Waiting for the first sample…"
        let ownApp = "Sapiens is in front (not recorded)"

        func live(_ value: @autoclosure () -> String) -> String { on ? value() : "—" }

        let idleSeconds = IdleMonitor.secondsSinceLastInput
        let audio = on ? MediaDeviceCollector.audioActivity() : (usingMicrophone: [], playing: [])

        return [
            Row(name: "Application in use",
                value: live(current.map(\.appName) ?? ownApp)),
            Row(name: "Detected by",
                value: live(activity.detectionSummary)),
            Row(name: "Time in this application",
                value: live(current.map { Format.duration($0.duration) } ?? "—")),
            Row(name: "Mouse activity",
                value: live(sample.map { "\($0.mouseClicks) clicks, \($0.mouseMoves) moves, \($0.scrolls) scrolls in the last \(Int($0.seconds)) s" } ?? waiting)),
            Row(name: "Keyboard activity",
                value: live(sample.map { "\($0.keyPresses) key presses in the last \(Int($0.seconds)) s" } ?? waiting)),
            Row(name: "Idle time",
                value: live(idleSeconds >= settings.secondsWithoutInputBeforeIdle
                            ? "Idle for \(Format.duration(idleSeconds))"
                            : "Active (last input \(Int(idleSeconds)) s ago, idle after \(Format.duration(settings.secondsWithoutInputBeforeIdle)))")),
            Row(name: "Multiple monitors",
                value: live("\(NSScreen.screens.count) display(s) connected")),
            Row(name: "Microphone status",
                value: live(audio.usingMicrophone.isEmpty ? "Not in use" : "In use by " + audio.usingMicrophone.joined(separator: ", "))),
            Row(name: "Audio playing",
                value: live(audio.playing.isEmpty ? "Nothing playing" : audio.playing.joined(separator: ", "))),
            Row(name: "Camera status",
                value: live(MediaDeviceCollector.cameraInUse ? "In use" : "Not in use")),
        ]
    }
}
