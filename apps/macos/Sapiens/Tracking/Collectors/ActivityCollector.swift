// SPDX-License-Identifier: AGPL-3.0-only
import AppKit

/// Tracks the app in use, its window title, the browser URL and idle time.
/// Produces `ActivitySegment`s: a new one starts whenever any of those change.
/// Time per application is derived from these segments.
final class ActivityCollector: Collector {
    private let store: ActivityStore
    private let settings: TrackingSettings
    private let browser = BrowserURLReader()
    private let focus = FocusResolver()
    private var timer: Timer?
    /// True while the last segment in the store is the one being extended.
    private var hasOpenSegment = false

    /// How the current app was detected, for the Live screen.
    var detectionSummary: String { focus.summary }
    /// The process currently in use, or nil while idle or clocked out.
    private(set) var focusedPID: pid_t?

    init(store: ActivityStore, settings: TrackingSettings) {
        self.store = store
        self.settings = settings
    }

    func start() {
        hasOpenSegment = false
        focus.start()
        timer = Timer.repeating(every: 1) { [weak self] in self?.tick() }
        tick()
    }

    func stop() {
        timer?.invalidate()
        timer = nil
        focus.stop()
        focusedPID = nil
        hasOpenSegment = false
    }

    private func tick() {
        let now = Date()
        let idleSeconds = IdleMonitor.secondsSinceLastInput

        if idleSeconds >= settings.idleThreshold {
            focusedPID = nil
            // Idle began when input stopped, not when the threshold was crossed.
            record(kind: .idle, appName: "Idle", bundleID: "", title: "", url: nil,
                   now: now, startedAt: now.addingTimeInterval(-idleSeconds))
            return
        }

        // Which app is really being used (not just what macOS calls frontmost).
        guard let target = focus.resolve() else {
            focusedPID = nil
            return
        }
        focusedPID = target.pid
        // Don't track our own dashboard.
        guard target.pid != ProcessInfo.processInfo.processIdentifier else {
            hasOpenSegment = false
            return
        }
        let url = browser.currentURL(bundleID: target.identity, window: target.window, windowTitle: target.windowTitle)

        record(kind: .active, appName: target.name, bundleID: target.identity,
               title: target.windowTitle, url: url, now: now, startedAt: now)
    }

    /// Extends the open segment if nothing changed, otherwise starts a new one.
    private func record(kind: ActivitySegment.Kind, appName: String, bundleID: String, title: String,
                        url: String?, now: Date, startedAt: Date) {
        if hasOpenSegment, let index = store.segments.indices.last {
            let last = store.segments[index]
            if last.kind == kind, last.bundleID == bundleID, last.windowTitle == title, last.url == url {
                store.segments[index].end = now
                return
            }
            // Close the previous segment where the new one begins.
            let boundary = max(last.start, min(startedAt, now))
            store.segments[index].end = boundary
            store.segments.append(ActivitySegment(kind: kind, start: boundary, end: now, appName: appName,
                                                  bundleID: bundleID, windowTitle: title, url: url))
            return
        }
        store.segments.append(ActivitySegment(kind: kind, start: now, end: now, appName: appName,
                                              bundleID: bundleID, windowTitle: title, url: url))
        hasOpenSegment = true
    }
}
