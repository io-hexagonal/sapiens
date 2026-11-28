// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

/// A named total, used by the dashboard charts and lists.
struct UsageRow: Identifiable {
    let name: String
    let seconds: TimeInterval
    var id: String { name }
}

/// Read-side helpers for the dashboard. All of them cover "today".
extension ActivityStore {
    private var startOfToday: Date { Calendar.current.startOfDay(for: Date()) }

    var todaySessions: [WorkSession] { sessions.filter { ($0.end ?? Date()) >= startOfToday } }
    var todaySegments: [ActivitySegment] { segments.filter { $0.end >= startOfToday } }
    var todaySamples: [InputSample] { inputSamples.filter { $0.start >= startOfToday } }
    var todayScreenshots: [Screenshot] { screenshots.filter { $0.takenAt >= startOfToday } }
    var todayDeviceUsage: [DeviceUsage] { deviceUsage.filter { ($0.end ?? Date()) >= startOfToday } }

    /// Clocked-in time today, including the session still running.
    var trackedToday: TimeInterval {
        todaySessions.reduce(0) { $0 + ($1.end ?? Date()).timeIntervalSince($1.start) }
    }

    func timeToday(_ kind: ActivitySegment.Kind) -> TimeInterval {
        todaySegments.filter { $0.kind == kind }.reduce(0) { $0 + $1.duration }
    }

    /// Share of sampled time that had any mouse or keyboard input (0...1).
    var activityLevelToday: Double {
        let samples = todaySamples
        let total = samples.reduce(0) { $0 + $1.seconds }
        guard total > 0 else { return 0 }
        return samples.filter(\.hasInput).reduce(0) { $0 + $1.seconds } / total
    }

    var appUsageToday: [UsageRow] {
        usage(todaySegments.filter { $0.kind == .active }) { $0.appName }
    }

    var siteUsageToday: [UsageRow] {
        usage(todaySegments.filter { $0.kind == .active }) { $0.host }
    }

    private func usage(_ segments: [ActivitySegment], by key: (ActivitySegment) -> String?) -> [UsageRow] {
        var totals: [String: TimeInterval] = [:]
        for segment in segments {
            guard let name = key(segment), !name.isEmpty else { continue }
            totals[name, default: 0] += segment.duration
        }
        return totals.map { UsageRow(name: $0.key, seconds: $0.value) }.sorted { $0.seconds > $1.seconds }
    }
}
