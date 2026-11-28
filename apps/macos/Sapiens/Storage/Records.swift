// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct WorkSession: Codable, Identifiable {
    var id = UUID()
    var start: Date
    var end: Date?
}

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

struct Screenshot: Codable, Identifiable {
    var id = UUID()
    var takenAt: Date
    var displayIndex: Int
    var fileName: String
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

struct Recording: Codable, Identifiable {
    var id = UUID()
    var start: Date
    var end: Date?
    var fileName: String
}

struct DeviceUsage: Codable, Identifiable {
    enum Device: String, Codable { case microphone, camera, audioOutput }

    var id = UUID()
    var device: Device
    var start: Date
    var end: Date?
    var appName: String? = nil
}

struct NetworkConnection: Codable, Identifiable {
    var id = UUID()
    var appID: String
    var appName: String
    var host: String
    var port: String
    var direction: String
    var transport: String
    var count: Int
    var firstSeen: Date
    var lastSeen: Date
}
