// SPDX-License-Identifier: AGPL-3.0-only
import AppKit
import ScreenCaptureKit

/// Takes a screenshot of every connected display:
///  - on a fixed interval, and
///  - (optional) on events: the app or window changes, or a burst of typing ends.
/// Event captures are rate-limited so a busy minute can't flood the disk.
/// Needs the Screen Recording permission.
final class ScreenshotCollector: Collector {
    /// Minimum gap between event-triggered captures. A trigger that lands inside the gap waits for it to end.
    private static let eventCooldown: TimeInterval = 10
    /// Typing counts as finished after this long without a key press (the debounce).
    private static let typingPause: TimeInterval = 2
    /// During non-stop typing, capture anyway after this long.
    private static let typingMaxWait: TimeInterval = 30

    private let store: ActivityStore
    private let settings: TrackingSettings
    private var intervalTimer: Timer?
    private var eventTimer: Timer?

    private var lastCaptureAt = Date.distantPast
    private var pending: Screenshot.Trigger?
    private var lastSegmentID: UUID?
    private var lastKeyCount: UInt32 = 0
    private var typingStartedAt: Date?
    private var lastKeyAt: Date?

    init(store: ActivityStore, settings: TrackingSettings) {
        self.store = store
        self.settings = settings
    }

    func start() {
        // The interval is read at clock-in; changes apply from the next clock-in.
        intervalTimer = Timer.repeating(every: settings.screenshotInterval) { [weak self] in self?.captureNow(.interval) }

        pending = nil
        typingStartedAt = nil
        lastSegmentID = store.segments.last?.id
        lastKeyCount = Self.keyPressCount
        eventTimer = Timer.repeating(every: 1) { [weak self] in self?.checkEvents() }

        captureNow(.interval)
    }

    func stop() {
        intervalTimer?.invalidate()
        intervalTimer = nil
        eventTimer?.invalidate()
        eventTimer = nil
    }

    func captureNow(_ trigger: Screenshot.Trigger = .manual) {
        lastCaptureAt = Date()
        Task { @MainActor in await capture(trigger) }
    }

    // MARK: Event triggers

    private static var keyPressCount: UInt32 {
        CGEventSource.counterForEventType(.combinedSessionState, eventType: .keyDown)
    }

    /// Runs once a second while clocked in.
    private func checkEvents() {
        guard settings.eventScreenshots else {
            pending = nil
            return
        }
        let now = Date()

        // App / window / URL change: the activity collector starts a new segment for each.
        if let latest = store.segments.last, latest.id != lastSegmentID {
            lastSegmentID = latest.id
            if latest.kind == .active {
                let previous = store.segments.dropLast().last
                let sameApp = previous?.bundleID == latest.bundleID
                // An app change outranks a window change that is still waiting.
                pending = (sameApp && pending != .appChange) ? .windowChange : .appChange
            }
        }

        // Typing, debounced: wait for a pause instead of capturing on every key.
        let keys = Self.keyPressCount
        if keys != lastKeyCount {
            lastKeyCount = keys
            lastKeyAt = now
            if typingStartedAt == nil { typingStartedAt = now }
        }
        if let started = typingStartedAt, let lastKey = lastKeyAt,
           now.timeIntervalSince(lastKey) >= Self.typingPause || now.timeIntervalSince(started) >= Self.typingMaxWait {
            typingStartedAt = nil
            if pending == nil { pending = .typing }
        }

        if let trigger = pending, now.timeIntervalSince(lastCaptureAt) >= Self.eventCooldown {
            pending = nil
            captureNow(trigger)
        }
    }

    // MARK: Capture

    @MainActor
    private func capture(_ trigger: Screenshot.Trigger) async {
        guard CGPreflightScreenCaptureAccess() else { return }
        do {
            let content = try await SCShareableContent.excludingDesktopWindows(false, onScreenWindowsOnly: true)
            let takenAt = Date()
            let stamp = Int(takenAt.timeIntervalSince1970 * 1000)

            for (index, display) in content.displays.enumerated() {
                let filter = SCContentFilter(display: display, excludingWindows: [])
                let config = SCStreamConfiguration()
                // Point size (not Retina pixels) keeps files small.
                config.width = display.width
                config.height = display.height

                let image = try await SCScreenshotManager.captureImage(contentFilter: filter, configuration: config)
                let rep = NSBitmapImageRep(cgImage: image)
                guard let data = rep.representation(using: .jpeg, properties: [.compressionFactor: 0.5]) else { continue }

                let fileName = "shot-\(stamp)-display\(index + 1).jpg"
                try data.write(to: store.mediaURL(fileName))
                store.screenshots.append(Screenshot(takenAt: takenAt, displayIndex: index + 1,
                                                    fileName: fileName, trigger: trigger))
            }
        } catch {
            NSLog("Sapiens: screenshot failed: \(error)")
        }
    }
}
