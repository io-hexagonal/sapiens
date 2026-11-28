// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct UsageRow: Identifiable {
    let name: String
    let seconds: TimeInterval
    var id: String { name }
}

extension ActivityStore {
    private var startOfToday: Date { Calendar.current.startOfDay(for: Date()) }

    var todaySessions: [SessionPeriod] { sessions.filter { ($0.end ?? Date()) >= startOfToday } }
    var todaySegments: [ActivitySegment] { segments.filter { $0.end >= startOfToday } }
    var todaySamples: [InputSample] { inputSamples.filter { $0.start >= startOfToday } }
    var todayDeviceUsage: [DeviceUsage] { deviceUsage.filter { ($0.end ?? Date()) >= startOfToday } }

    var timeInSessionToday: TimeInterval {
        todaySessions.reduce(0) { $0 + ($1.end ?? Date()).timeIntervalSince($1.start) }
    }

    func timeToday(_ kind: ActivitySegment.Kind) -> TimeInterval {
        todaySegments.filter { $0.kind == kind }.reduce(0) { $0 + $1.duration }
    }

    var shareOfSampledTimeWithInputToday: Double {
        let samples = todaySamples
        let total = samples.reduce(0) { $0 + $1.seconds }
        guard total > 0 else { return 0 }
        return samples.filter(\.hasInput).reduce(0) { $0 + $1.seconds } / total
    }

    var appUsageToday: [UsageRow] {
        var secondsByApp: [String: TimeInterval] = [:]
        for segment in todaySegments where segment.kind == .active && !segment.appName.isEmpty {
            secondsByApp[segment.appName, default: 0] += segment.duration
        }
        return secondsByApp.map { UsageRow(name: $0.key, seconds: $0.value) }.sorted { $0.seconds > $1.seconds }
    }
}
