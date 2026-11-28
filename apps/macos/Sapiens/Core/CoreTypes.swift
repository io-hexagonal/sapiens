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
    let evidence: [String]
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
    let notes: [String]
    let wantsOrigin: [String]
}
