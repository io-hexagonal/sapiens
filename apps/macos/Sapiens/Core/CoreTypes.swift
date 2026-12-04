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

enum DeclaredDeviceKind: String, Encodable, CaseIterable {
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
    var connectionsOfProgramsThatCouldNotBeNamed: UInt32 = 0
    var secondsNotObservedBeforeThisOne: UInt32 = 0
    var isNetworkVisible: Bool
}

struct MachineEnvironment: Encodable {
    var canReadKeyboardFocus: Bool
    var canCountInput: Bool
    var canReadWhetherWindowsHideFromCapture: Bool
    var canReadSoundInputs: Bool
    var canReadCameras: Bool
    var displayCount: UInt32
    var isMirrored: Bool
    var isVirtualMachine: Bool
}

enum Signature: String, Encodable, CaseIterable {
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

struct BlindSpot: Decodable, Hashable {
    let what: String
    let detail: String
}

enum Policy: String, Codable, CaseIterable {
    case notAllowed, allowedIfDisclosed, allowed
}

enum ObservationLevel: String, Codable, CaseIterable {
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

enum LinkRefusalReason: String, Decodable, CaseIterable {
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

enum EndedBy: String, Codable, CaseIterable {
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

struct SessionSummary: Decodable, Equatable {
    let startedAt: String
    let endedAt: String
    let endedBy: EndedBy
    let isRehearsal: Bool
    let secondsCovered: Int
}
