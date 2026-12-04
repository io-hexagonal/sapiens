// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

#if DEBUG
enum Usage: String, Decodable, CaseIterable {
    case activeUse, passiveUse, background, idle
}

struct Surface: Decodable {
    let name: String
    let isActive: Bool
    let detail: String
}

enum AiFindingLevel: String, Decodable, CaseIterable {
    case hiddenAssistant
    case suspected
    case aiUse
}

struct AiFinding: Decodable {
    let level: AiFindingLevel
    let label: String
    let evidence: [EvidenceLine]
}

struct EvidenceLine: Decodable, Hashable {
    let seen: String
    let measure: String?
    let services: [String]
}

struct UsageSeconds: Decodable {
    let usage: Usage
    let label: String
    let seconds: Int
}

struct AppEvidence: Decodable {
    let name: String
    let usage: Usage
    let usageLabel: String
    let reason: String
    let flags: [String]
    let finding: AiFinding?
    let surfaces: [Surface]
    let secondsByUsage: [UsageSeconds]
    let isUserFacing: Bool
}

struct EvidenceThisSecond: Decodable {
    let apps: [AppEvidence]
    let notCovered: [BlindSpot]
    let originsWanted: [String]
}

struct ReportedAiFinding: Decodable {
    let level: AiFindingLevel
    let label: String
    let isWithinPolicy: Bool
    let evidence: [EvidenceLine]
}

struct AppReport: Decodable {
    let name: String
    let icon: String?
    let usageAtTheEnd: Usage
    let usageAtTheEndLabel: String
    let secondsByUsage: [UsageSeconds]
    let microphoneSeconds: Int
    let finding: ReportedAiFinding?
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

enum SoftwareDevices: String, Decodable, CaseIterable {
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
#endif
