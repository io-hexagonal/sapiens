// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

/// One clock-in / clock-out period.
struct WorkSession: Codable, Identifiable {
    var id = UUID()
    var start: Date
    var end: Date?
}

/// A stretch of time spent in one app / window / URL, or idle.
struct ActivitySegment: Codable, Identifiable {
    enum Kind: String, Codable { case active, idle }

    var id = UUID()
    var kind: Kind
    var start: Date
    var end: Date
    var appName: String
    var bundleID: String
    var windowTitle: String
    var url: String?

    var duration: TimeInterval { end.timeIntervalSince(start) }
    var host: String? { url.flatMap { URL(string: $0)?.host } }
}

/// Mouse and keyboard event counts over a short window. Counts only, never content.
struct InputSample: Codable, Identifiable {
    var id = UUID()
    var start: Date
    var seconds: TimeInterval
    var keyPresses: Int
    var mouseClicks: Int
    var mouseMoves: Int
    var scrolls: Int

    var hasInput: Bool { keyPresses + mouseClicks + mouseMoves + scrolls > 0 }
}

/// A still capture of one display. The image lives in the media folder.
struct Screenshot: Codable, Identifiable {
    var id = UUID()
    var takenAt: Date
    var displayIndex: Int
    var fileName: String
    /// What caused the capture. Missing on screenshots saved before triggers existed.
    var trigger: Trigger? = nil

    enum Trigger: String, Codable {
        case interval, appChange, windowChange, typing, manual

        var label: String {
            switch self {
            case .interval: "Timer"
            case .appChange: "App change"
            case .windowChange: "Window change"
            case .typing: "Typing"
            case .manual: "Manual"
            }
        }
    }
}

/// One video segment of continuous screen recording.
struct Recording: Codable, Identifiable {
    var id = UUID()
    var start: Date
    var end: Date?
    var fileName: String
}

/// A period during which an app used the microphone or played audio, or the camera was on.
struct DeviceUsage: Codable, Identifiable {
    enum Device: String, Codable { case microphone, camera, audioOutput }

    var id = UUID()
    var device: Device
    var start: Date
    var end: Date?
    /// The app using the microphone or playing audio. Not known for the camera.
    var appName: String? = nil
}

/// Network connections one app made to one destination, counted together.
struct NetworkConnection: Codable, Identifiable {
    var id = UUID()
    /// Signing identifier of the app that owns the connections, e.g. "com.apple.Safari".
    var appID: String
    var appName: String
    var host: String
    var port: String
    /// "out" (the app connected to the host) or "in" (the host connected to the app).
    var direction: String
    /// "TCP", "UDP" or the protocol number.
    var transport: String
    var count: Int
    var firstSeen: Date
    var lastSeen: Date
}
