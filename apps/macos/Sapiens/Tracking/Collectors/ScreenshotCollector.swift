// SPDX-License-Identifier: AGPL-3.0-only
import AppKit
import ScreenCaptureKit

final class ScreenshotCollector: Collector {
    private static let cooldownSecondsBetweenEventCaptures: TimeInterval = 10
    private static let secondsOfPauseThatEndTyping: TimeInterval = 2
    private static let maxSecondsOfTypingBeforeCapture: TimeInterval = 30
    private static let jpegQuality = 0.5

    private let store: ActivityStore
    private let settings: TrackingSettings
    private var intervalTimer: Timer?
    private var eventTimer: Timer?

    private var lastCaptureAt = Date.distantPast
    private var waitingTrigger: Screenshot.Trigger?
    private var lastSegmentID: UUID?
    private var lastKeyCount: UInt32 = 0
    private var typingStartedAt: Date?
    private var lastKeyAt: Date?

    init(store: ActivityStore, settings: TrackingSettings) {
        self.store = store
        self.settings = settings
    }

    func start() {
        let secondsBetweenScreenshotsAtClockIn = settings.secondsBetweenScreenshots
        intervalTimer = Timer.repeating(every: secondsBetweenScreenshotsAtClockIn) { [weak self] in self?.captureNow(.interval) }

        waitingTrigger = nil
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
}

private extension ScreenshotCollector {
    static var keyPressCount: UInt32 {
        CGEventSource.counterForEventType(.combinedSessionState, eventType: .keyDown)
    }

    func checkEvents() {
        guard settings.eventScreenshots else {
            waitingTrigger = nil
            return
        }
        let now = Date()
        noteAnAppOrWindowChange()
        noteTypingOnceItPausesOrGoesOnTooLong(now: now)
        captureWaitingTriggerAfterCooldown(now: now)
    }

    func noteAnAppOrWindowChange() {
        guard let newestSegment = store.segments.last, newestSegment.id != lastSegmentID else { return }
        lastSegmentID = newestSegment.id
        guard newestSegment.kind == .active else { return }
        let previous = store.segments.dropLast().last
        let isSameApp = previous?.bundleID == newestSegment.bundleID
        let anAppChangeIsAlreadyWaiting = waitingTrigger == .appChange
        waitingTrigger = (isSameApp && !anAppChangeIsAlreadyWaiting) ? .windowChange : .appChange
    }

    func noteTypingOnceItPausesOrGoesOnTooLong(now: Date) {
        let keys = Self.keyPressCount
        if keys != lastKeyCount {
            lastKeyCount = keys
            lastKeyAt = now
            if typingStartedAt == nil { typingStartedAt = now }
        }
        if let started = typingStartedAt, let lastKey = lastKeyAt,
           now.timeIntervalSince(lastKey) >= Self.secondsOfPauseThatEndTyping
            || now.timeIntervalSince(started) >= Self.maxSecondsOfTypingBeforeCapture {
            typingStartedAt = nil
            if waitingTrigger == nil { waitingTrigger = .typing }
        }
    }

    func captureWaitingTriggerAfterCooldown(now: Date) {
        if let trigger = waitingTrigger,
           now.timeIntervalSince(lastCaptureAt) >= Self.cooldownSecondsBetweenEventCaptures {
            waitingTrigger = nil
            captureNow(trigger)
        }
    }
}

private extension ScreenshotCollector {
    @MainActor
    func capture(_ trigger: Screenshot.Trigger) async {
        guard CGPreflightScreenCaptureAccess() else { return }
        do {
            let content = try await SCShareableContent.excludingDesktopWindows(false, onScreenWindowsOnly: true)
            let takenAt = Date()
            let stamp = Int(takenAt.timeIntervalSince1970 * 1000)

            for (index, display) in content.displays.enumerated() {
                let filter = SCContentFilter(display: display, excludingWindows: [])
                let image = try await SCScreenshotManager.captureImage(contentFilter: filter,
                                                                       configuration: Self.configurationInPointsNotRetinaPixels(for: display))
                let rep = NSBitmapImageRep(cgImage: image)
                guard let data = rep.representation(using: .jpeg, properties: [.compressionFactor: Self.jpegQuality]) else { continue }

                let fileName = "shot-\(stamp)-display\(index + 1).jpg"
                try data.write(to: store.mediaURL(fileName))
                store.screenshots.append(Screenshot(takenAt: takenAt, displayIndex: index + 1,
                                                    fileName: fileName, trigger: trigger))
            }
        } catch {
            NSLog("Sapiens: screenshot failed: \(error)")
        }
    }

    static func configurationInPointsNotRetinaPixels(for display: SCDisplay) -> SCStreamConfiguration {
        let configuration = SCStreamConfiguration()
        configuration.width = display.width
        configuration.height = display.height
        return configuration
    }
}
