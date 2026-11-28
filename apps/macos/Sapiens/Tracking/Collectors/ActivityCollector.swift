// SPDX-License-Identifier: AGPL-3.0-only
import AppKit

final class ActivityCollector: Collector {
    private let store: ActivityStore
    private let settings: TrackingSettings
    private let browser = BrowserURLReader()
    private let focus = FocusResolver()
    private var timer: Timer?
    private var isExtendingLastSegment = false

    var detectionSummary: String { focus.summary }
    private(set) var focusedPID: pid_t?

    init(store: ActivityStore, settings: TrackingSettings) {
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
            record(kind: .idle, appName: "Idle", bundleID: "", title: "", url: nil,
                   now: now, startedAt: momentInputStopped)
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
        let url = browser.currentURL(bundleID: target.identity, window: target.window, windowTitle: target.windowTitle)

        record(kind: .active, appName: target.name, bundleID: target.identity,
               title: target.windowTitle, url: url, now: now, startedAt: now)
    }

    private func record(kind: ActivitySegment.Kind, appName: String, bundleID: String, title: String,
                        url: String?, now: Date, startedAt: Date) {
        if isExtendingLastSegment, let index = store.segments.indices.last {
            let last = store.segments[index]
            if last.kind == kind, last.bundleID == bundleID, last.windowTitle == title, last.url == url {
                store.segments[index].end = now
                return
            }
            let boundaryBetweenSegments = max(last.start, min(startedAt, now))
            store.segments[index].end = boundaryBetweenSegments
            store.segments.append(ActivitySegment(kind: kind, start: boundaryBetweenSegments, end: now,
                                                  appName: appName, bundleID: bundleID, windowTitle: title, url: url))
            return
        }
        store.segments.append(ActivitySegment(kind: kind, start: now, end: now, appName: appName,
                                              bundleID: bundleID, windowTitle: title, url: url))
        isExtendingLastSegment = true
    }
}
