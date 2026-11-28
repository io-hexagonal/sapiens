// SPDX-License-Identifier: AGPL-3.0-only
import AppKit
import ScreenCaptureKit

/// Continuous screen recording of the main display, written as short video segments.
/// Only runs when enabled in settings. Needs the Screen Recording permission.
/// Prototype limits: main display only, low frame rate, setting applies from the next clock-in.
final class ScreenRecordingCollector: NSObject, Collector, SCRecordingOutputDelegate {
    private static let segmentLength: TimeInterval = 300
    private static let framesPerSecond: Int32 = 2

    private let store: ActivityStore
    private let settings: TrackingSettings
    private var rotateTimer: Timer?
    private var stream: SCStream?
    private var output: SCRecordingOutput?
    private var currentRecordingID: UUID?

    init(store: ActivityStore, settings: TrackingSettings) {
        self.store = store
        self.settings = settings
    }

    func start() {
        guard settings.recordingEnabled else { return }
        Task { @MainActor in await beginSegment() }
        rotateTimer = Timer.repeating(every: Self.segmentLength) { [weak self] in
            Task { @MainActor in
                await self?.endSegment()
                await self?.beginSegment()
            }
        }
    }

    func stop() {
        rotateTimer?.invalidate()
        rotateTimer = nil
        Task { @MainActor in await endSegment() }
    }

    @MainActor
    private func beginSegment() async {
        guard stream == nil, CGPreflightScreenCaptureAccess() else { return }
        do {
            let content = try await SCShareableContent.excludingDesktopWindows(false, onScreenWindowsOnly: true)
            guard let display = content.displays.first else { return }

            let config = SCStreamConfiguration()
            config.width = display.width
            config.height = display.height
            config.minimumFrameInterval = CMTime(value: 1, timescale: Self.framesPerSecond)

            let start = Date()
            let fileName = "recording-\(Int(start.timeIntervalSince1970)).mp4"
            let outputConfig = SCRecordingOutputConfiguration()
            outputConfig.outputURL = store.mediaURL(fileName)
            outputConfig.videoCodecType = .hevc
            outputConfig.outputFileType = .mp4

            let stream = SCStream(filter: SCContentFilter(display: display, excludingWindows: []),
                                  configuration: config, delegate: nil)
            let output = SCRecordingOutput(configuration: outputConfig, delegate: self)
            try stream.addRecordingOutput(output)
            try await stream.startCapture()

            let recording = Recording(start: start, fileName: fileName)
            store.recordings.append(recording)
            self.stream = stream
            self.output = output
            currentRecordingID = recording.id
        } catch {
            NSLog("Sapiens: recording failed to start: \(error)")
        }
    }

    @MainActor
    private func endSegment() async {
        guard let stream else { return }
        self.stream = nil
        output = nil
        try? await stream.stopCapture()
        if let index = store.recordings.firstIndex(where: { $0.id == currentRecordingID }) {
            store.recordings[index].end = Date()
        }
        currentRecordingID = nil
    }
}
