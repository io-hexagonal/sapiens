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
    var destinations: [String] = []
}

enum DeclaredDeviceKind: String, Encodable {
    case builtIn, external, phone, software, combined, unknown
}

struct DeviceProvider: Encodable {
    var identifier: String
    var maker: String?
    var isPartOfTheOperatingSystem: Bool
}

struct SoundInput: Encodable {
    var app: String
    var declaredKind: DeclaredDeviceKind
    var provider: DeviceProvider?
    var isAlsoASoundOutputOfTheApp = false
}

struct Camera: Encodable {
    var declaredKind: DeclaredDeviceKind
    var provider: DeviceProvider?
    var isInUse: Bool?

    private enum CodingKeys: String, CodingKey {
        case declaredKind, provider, isInUse
    }

    func encode(to encoder: Encoder) throws {
        var container = encoder.container(keyedBy: CodingKeys.self)
        try container.encode(declaredKind, forKey: .declaredKind)
        try container.encodeIfPresent(provider, forKey: .provider)
        try container.encode(isInUse, forKey: .isInUse)
    }
}

struct SecondSnapshot: Encodable {
    var cpuByApp: [String: Double] = [:]
    var windows: [WindowFact] = []
    var appsOfOffScreenWindowsHiddenFromCapture: [String] = []
    var focusedApp: String?
    var secondsSinceTheLastInput: UInt32 = 0
    var input = InputCounts()
    var playingApps: [String] = []
    var microphoneApps: [String] = []
    var soundInputs: [SoundInput] = []
    var cameras: [Camera] = []
    var connections: [String: ConnectionBurst] = [:]
    var isNetworkVisible: Bool
}

struct MachineEnvironment: Encodable {
    var canReadKeyboardFocus: Bool
    var canReadWhetherWindowsHideFromCapture: Bool
    var canReadSoundInputs: Bool
    var canReadCameras: Bool
    var displayCount: UInt32
    var isMirrored: Bool
    var isVirtualMachine: Bool
}

enum Signature: String, Encodable {
    case unknown
    case unsigned
    case selfSigned
    case developer
}

struct Origin: Encodable {
    var location = ""
    var signature = Signature.unknown
    var isInUnusualPlace = false
    var launcher: String?
    var hasNameTwin = false
    var isPartOfTheOperatingSystem = false
    var icon: String?
}

enum Usage: String, Decodable {
    case activeUse, passiveUse, background, idle
}

struct Surface: Decodable, Identifiable {
    let name: String
    let isActive: Bool
    let detail: String
    var id: String { name }
}

enum FindingLevel: String, Decodable, CaseIterable {
    case hiddenAssistant
    case suspected
    case aiUse

    var rank: Int { Self.allCases.firstIndex(of: self) ?? Self.allCases.count }
}

struct AiFinding: Decodable {
    let level: FindingLevel
    let label: String
    let evidence: [EvidenceLine]
}

struct EvidenceLine: Decodable, Hashable {
    let seen: String
    let measure: String?
    let services: [String]
}

struct BlindSpot: Decodable, Hashable {
    let what: String
    let detail: String
}

struct UsageSeconds: Decodable {
    let usage: Usage
    let label: String
    let seconds: Int
}

struct AppEvidence: Decodable, Identifiable {
    let name: String
    let usage: Usage
    let usageLabel: String
    let reason: String
    let flags: [String]
    let finding: AiFinding?
    let surfaces: [Surface]
    let secondsByUsage: [UsageSeconds]
    let isUserFacing: Bool
    var id: String { name }
}

struct EvidenceThisSecond: Decodable {
    let apps: [AppEvidence]
    let notCovered: [BlindSpot]
    let originsWanted: [String]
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
    let logo: String?
    let interviewer: String
    let interviewerEmail: String
    let title: String
    let startsAt: String
    let minutes: Int
    let policy: Policy
    let level: ObservationLevel
    let reportKey: String

    func encode(to encoder: Encoder) throws {
        var fields = encoder.container(keyedBy: CodingKeys.self)
        try fields.encode(version, forKey: .version)
        try fields.encode(id, forKey: .id)
        try fields.encode(company, forKey: .company)
        try fields.encode(logo, forKey: .logo)
        try fields.encode(interviewer, forKey: .interviewer)
        try fields.encode(interviewerEmail, forKey: .interviewerEmail)
        try fields.encode(title, forKey: .title)
        try fields.encode(startsAt, forKey: .startsAt)
        try fields.encode(minutes, forKey: .minutes)
        try fields.encode(policy, forKey: .policy)
        try fields.encode(level, forKey: .level)
        try fields.encode(reportKey, forKey: .reportKey)
    }
}

enum LinkRefusalReason: String, Decodable {
    case missing, unreadable, unknownVersion, invalid
}

struct LinkRefusal: Decodable, Equatable, Error {
    let reason: LinkRefusalReason
    let problems: [String]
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

struct ReportWriter: Codable, Equatable {
    let version: String
    let build: String
}

struct SessionClosing: Encodable {
    let endedAt: String
    let endedBy: EndedBy
    let writtenBy: ReportWriter
}

struct SessionSummary: Decodable {
    let startedAt: String
    let endedAt: String
    let endedBy: EndedBy
    let isRehearsal: Bool
    let secondsCovered: Int
}

struct SessionFinding: Decodable {
    let level: FindingLevel
    let label: String
    let isWithinPolicy: Bool
    let evidence: [EvidenceLine]
}

struct AppReport: Decodable, Identifiable {
    let name: String
    let icon: String?
    let usageAtTheEnd: Usage
    let usageAtTheEndLabel: String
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

struct DeviceLine: Decodable, Equatable {
    let seen: String
    let measure: String?
    let note: String?
}

struct LinesOfAnApp: Decodable, Equatable {
    let app: String
    let lines: [DeviceLine]
}

enum CameraAndMicrophoneLevel: String, Decodable, CaseIterable {
    case alteredCameraOrVoice
    case suspected
    case softwareDeviceUse
}

enum SoftwareDevices: String, Decodable {
    case camera, microphone, cameraAndMicrophone
}

struct CameraAndMicrophoneFinding: Decodable, Equatable {
    let level: CameraAndMicrophoneLevel
    let label: String
    let softwareDevices: SoftwareDevices
}

struct CameraAndMicrophone: Decodable, Equatable {
    let cameras: [DeviceLine]
    let soundInputs: [LinesOfAnApp]
    let programsByName: [LinesOfAnApp]
    let finding: CameraAndMicrophoneFinding?
}

struct SessionReport: Decodable {
    let version: Int
    let invitation: Invitation?
    let session: SessionSummary
    let writtenBy: ReportWriter
    let notCovered: [BlindSpot]
    let apps: [AppReport]
    let cameraAndMicrophone: CameraAndMicrophone?
    let partsOfTheOperatingSystemLeftOut: Int
    let timeline: [FocusStretch]
}
