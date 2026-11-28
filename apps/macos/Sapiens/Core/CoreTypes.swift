// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct WindowFact: Encodable {
    var app: String
    var width: Double
    var height: Double
    var alpha: Double = 1
    var isNormalLevel = true
    var isHiddenFromCapture = false
}

struct InputCounts: Encodable {
    var keys: UInt32 = 0
    var clicks: UInt32 = 0
    var scrolls: UInt32 = 0
}

struct ConnectionBurst: Encodable {
    var count: UInt32 = 0
    var hosts: [String] = []
}

struct SecondSnapshot: Encodable {
    var cpuByApp: [String: Double] = [:]
    var windows: [WindowFact] = []
    var offScreenHiddenApps: [String] = []
    var focusedApp: String?
    var input = InputCounts()
    var playingApps: [String] = []
    var recordingApps: [String] = []
    var connections: [String: ConnectionBurst] = [:]
    var bundledApps: [String] = []
    var isNetworkVisible = true
}

struct SessionContext: Encodable {
    var canReadKeyboardFocus = true
    var displayCount: UInt32 = 1
    var isMirrored = false
    var isVirtualMachine = false
}

enum Signature: String, Encodable {
    case unknown
    case unsigned
    case selfSigned
    case developer
}

struct Provenance: Encodable {
    var location = ""
    var signature = Signature.unknown
    var isInUnusualPlace = false
    var launcher: String?
    var hasNameTwin = false
}

enum Assessment: String, Decodable {
    case activeUse, passiveUse, background, idle
}

struct EvidenceLeaf: Decodable, Identifiable {
    let name: String
    let active: Bool
    let detail: String
    var id: String { name }
}

struct AIFinding: Decodable {
    enum Level: String, Decodable, CaseIterable {
        case hiddenAssistant
        case suspected
        case aiUse

        var rank: Int { Self.allCases.firstIndex(of: self) ?? Self.allCases.count }
    }

    let level: Level
    let label: String
    let evidence: [EvidenceLine]
}

struct EvidenceLine: Decodable, Hashable {
    let seen: String
    let measure: String?
}

struct BlindSpot: Decodable, Hashable {
    let what: String
    let detail: String
}

struct TotalSeconds: Decodable {
    let assessment: Assessment
    let label: String
    let seconds: Int
}

struct AppEvidence: Decodable, Identifiable {
    let name: String
    let isBundledApp: Bool
    let assessment: Assessment
    let assessmentLabel: String
    let reason: String
    let flags: [String]
    let ai: AIFinding?
    let leaves: [EvidenceLeaf]
    let totals: [TotalSeconds]
    let isUserFacing: Bool
    var id: String { name }
}

struct Report: Decodable {
    let apps: [AppEvidence]
    let notCovered: [BlindSpot]
    let wantsOrigin: [String]
}

enum Policy: String, Codable {
    case notAllowed, allowedIfDisclosed, allowed
}

enum ObservationLevel: String, Codable {
    case standard, full
}

struct Invitation: Codable, Equatable {
    let version: Int
    let id: String
    let company: String
    let interviewer: String
    let title: String
    let startsAt: String
    let minutes: Int
    let policy: Policy
    let level: ObservationLevel
}

struct SessionOpening: Codable, Equatable {
    let invitation: Invitation?
    let startedAt: String
    let isRehearsal: Bool

    func encode(to encoder: Encoder) throws {
        var fields = encoder.container(keyedBy: CodingKeys.self)
        try fields.encode(invitation, forKey: .invitation)
        try fields.encode(startedAt, forKey: .startedAt)
        try fields.encode(isRehearsal, forKey: .isRehearsal)
    }
}

enum EndedBy: String, Codable {
    case schedule, candidate
}

struct SessionClosing: Encodable {
    let endedAt: String
    let endedBy: EndedBy
}

struct SessionSummary: Decodable {
    let startedAt: String
    let endedAt: String
    let endedBy: EndedBy
    let isRehearsal: Bool
    let secondsCovered: Int
}

struct UsageSeconds: Decodable {
    let usage: Assessment
    let label: String
    let seconds: Int
}

struct SessionFinding: Decodable {
    let level: AIFinding.Level
    let label: String
    let isWithinPolicy: Bool
    let evidence: [EvidenceLine]
}

struct AppReport: Decodable, Identifiable {
    let name: String
    let usage: Assessment
    let usageLabel: String
    let secondsByUsage: [UsageSeconds]
    let microphoneSeconds: Int
    let finding: SessionFinding?
    var id: String { name }
}

struct FocusStretch: Decodable, Equatable {
    let app: String
    let fromSecond: Int
    let toSecond: Int
}

struct SessionReport: Decodable {
    let version: Int
    let invitation: Invitation?
    let session: SessionSummary
    let notCovered: [BlindSpot]
    let apps: [AppReport]
    let timeline: [FocusStretch]
}
