// SPDX-License-Identifier: AGPL-3.0-only
import AppKit
import Observation

@Observable
final class ActivityCollector: Collector {
    private static let nameShownWhileNoInputArrives = "Idle"

    @ObservationIgnored private let store: ActivityStore
    @ObservationIgnored private let settings: SessionSettings
    @ObservationIgnored private let focus = FocusResolver()
    @ObservationIgnored private var timer: Timer?
    @ObservationIgnored private var isExtendingLastSegment = false

    var detectionSummary: String { focus.summary }
    private(set) var focusedPID: pid_t?

    init(store: ActivityStore, settings: SessionSettings) {
        self.store = store
        self.settings = settings
    }

    func start() {
        isExtendingLastSegment = false
        focus.start()
        timer = Timer.repeating(every: 1) { [weak self] in self?.recordOneSecond() }
        recordOneSecond()
    }

    func stop() {
        timer?.invalidate()
        timer = nil
        focus.stop()
        focusedPID = nil
        isExtendingLastSegment = false
    }

    private func recordOneSecond() {
        let now = Date()
        let idleSeconds = IdleMonitor.secondsSinceLastInput

        if idleSeconds >= settings.secondsWithoutInputBeforeIdle {
            focusedPID = nil
            let momentInputStopped = now.addingTimeInterval(-idleSeconds)
            record(kind: .idle, appName: Self.nameShownWhileNoInputArrives, now: now, startedAt: momentInputStopped)
            return
        }

        guard let target = focus.resolve() else {
            focusedPID = nil
            return
        }
        focusedPID = target.pid
        let isThisAppsOwnWindow = target.pid == ProcessInfo.processInfo.processIdentifier
        guard !isThisAppsOwnWindow else {
            isExtendingLastSegment = false
            return
        }
        record(kind: .active, appName: target.name, now: now, startedAt: now)
    }

    private func record(kind: ActivitySegment.Kind, appName: String, now: Date, startedAt: Date) {
        if isExtendingLastSegment, let index = store.segments.indices.last {
            let last = store.segments[index]
            if last.kind == kind, last.appName == appName {
                store.segments[index].end = now
                return
            }
            let boundaryBetweenSegments = max(last.start, min(startedAt, now))
            store.segments[index].end = boundaryBetweenSegments
            store.segments.append(ActivitySegment(kind: kind, start: boundaryBetweenSegments, end: now, appName: appName))
            return
        }
        store.segments.append(ActivitySegment(kind: kind, start: now, end: now, appName: appName))
        isExtendingLastSegment = true
    }
}
