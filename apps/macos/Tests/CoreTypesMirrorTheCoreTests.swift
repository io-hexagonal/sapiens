// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class CoreTypesMirrorTheCoreTests: XCTestCase {
    private static let iconOfOnePixel =
        "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP4z8DwHwAFAAH/q842iQAAAABJRU5ErkJggg=="

    private func everyField() throws -> [String: Any] {
        let fixture = try JSONSerialization.jsonObject(with: SharedFixtures.format("every-field-a-host-sends-and-reads.json"))
        return try XCTUnwrap(fixture as? [String: Any])
    }

    private func part(_ names: String..., of fixture: [String: Any]) throws -> Any {
        try names.reduce(fixture as Any) { inside, name in try XCTUnwrap((inside as? [String: Any])?[name], name) }
    }

    private func json(_ value: some Encodable) throws -> Any {
        try JSONSerialization.jsonObject(with: JSONEncoder().encode(value))
    }

    private func fields(inJSON value: Any, at path: String = "") -> Set<String> {
        if let object = value as? [String: Any] {
            return object.reduce(into: [path]) { $0.formUnion(fields(inJSON: $1.value, at: "\(path).\($1.key)")) }
        }
        if let list = value as? [Any] {
            return list.reduce(into: [path]) { $0.formUnion(fields(inJSON: $1, at: "\(path)[]")) }
        }
        return [path]
    }

    private func fields(read value: Any, at path: String = "") -> Set<String> {
        let mirror = Mirror(reflecting: value)
        switch mirror.displayStyle {
        case .optional:
            return mirror.children.first.map { fields(read: $0.value, at: path) } ?? [path]
        case .collection:
            return mirror.children.reduce(into: [path]) { $0.formUnion(fields(read: $1.value, at: "\(path)[]")) }
        case .struct:
            return mirror.children.reduce(into: [path]) { $0.formUnion(fields(read: $1.value, at: "\(path).\($1.label ?? "?")")) }
        default:
            return [path]
        }
    }

    private func assertSwiftSends(_ sent: some Encodable, whatTheCoreReadsIn expected: Any, _ what: String) throws {
        let written = try json(sent)
        let onlyInTheCore = fields(inJSON: expected).subtracting(fields(inJSON: written)).sorted()
        let onlyInSwift = fields(inJSON: written).subtracting(fields(inJSON: expected)).sorted()
        XCTAssertEqual(onlyInTheCore, [], "\(what): the core reads fields CoreTypes.swift does not send")
        XCTAssertEqual(onlyInSwift, [], "\(what): CoreTypes.swift sends fields the core does not read")
        XCTAssertEqual(written as? NSDictionary, expected as? NSDictionary, "\(what) is not written as the core writes it")
    }

    private func assertSwiftReads<Read: Decodable>(_ type: Read.Type, everyFieldOf written: Any, _ what: String) throws {
        let read = try JSONDecoder().decode(type, from: JSONSerialization.data(withJSONObject: written))
        let onlyInTheCore = fields(inJSON: written).subtracting(fields(read: read)).sorted()
        let onlyInSwift = fields(read: read).subtracting(fields(inJSON: written)).sorted()
        XCTAssertEqual(onlyInTheCore, [], "\(what): the core writes fields CoreTypes.swift does not read")
        XCTAssertEqual(onlyInSwift, [], "\(what): CoreTypes.swift reads fields the core does not write")
    }

    private var provider: DeviceProvider {
        DeviceProvider(identifier: "com.example.driver", maker: "Example Audio", isPartOfTheOperatingSystem: true)
    }

    func testASnapshotIsSentWithEveryFieldTheCoreReads() throws {
        var snapshot = SecondSnapshot(isNetworkVisible: true)
        snapshot.cpuByApp = ["Editor": 12.5]
        snapshot.windows = [WindowFact(app: "Editor", width: 1280, height: 720, alpha: 0.5, isNormalLevel: false, isHiddenFromCapture: true)]
        snapshot.appsOfOffScreenWindowsHiddenFromCapture = ["Helper"]
        snapshot.focusedApp = "Editor"
        snapshot.secondsSinceTheLastInput = 3
        snapshot.input = InputCounts(keys: 4, clicks: 2, scrolls: 1)
        snapshot.playingApps = ["Meeting"]
        snapshot.microphoneApps = ["Meeting"]
        snapshot.soundInputs = [SoundInput(app: "Meeting", declaredKind: .software, provider: provider, isAlsoASoundOutputOfTheApp: true)]
        snapshot.cameras = [Camera(declaredKind: .builtIn, provider: provider, isInUse: true)]
        snapshot.connections = ["Editor": ConnectionBurst(count: 2, destinations: ["api.example.com"])]
        snapshot.connectionsOfProgramsThatCouldNotBeNamed = 1
        snapshot.secondsNotObservedBeforeThisOne = 2
        try assertSwiftSends(snapshot, whatTheCoreReadsIn: part("observe", "snapshot", of: everyField()), "the snapshot")
    }

    func testTheEnvironmentIsSentWithEveryFieldTheCoreReads() throws {
        let environment = MachineEnvironment(canReadKeyboardFocus: true, canCountInput: true, canReadWhetherWindowsHideFromCapture: true,
                                             canReadSoundInputs: true, canReadCameras: true, displayCount: 2, isMirrored: true,
                                             isVirtualMachine: true)
        try assertSwiftSends(environment, whatTheCoreReadsIn: part("observe", "environment", of: everyField()), "the environment")
    }

    func testAnOriginIsSentWithEveryFieldTheCoreReads() throws {
        let origin = Origin(location: "/Applications/Editor.app", signature: .developer, isInUnusualPlace: true, launcher: "Terminal",
                            hasNameTwin: true, isPartOfTheOperatingSystem: true, icon: Self.iconOfOnePixel)
        try assertSwiftSends(origin, whatTheCoreReadsIn: part("learn", "origins", "Editor", of: everyField()), "the origin")
    }

    func testEveryFieldOfTheEvidenceOfASecondIsRead() throws {
        try assertSwiftReads(EvidenceThisSecond.self, everyFieldOf: part("evidenceThisSecond", of: everyField()), "the evidence of a second")
    }

    func testEveryFieldOfTheReplyToBeginIsRead() throws {
        try assertSwiftReads(CoreSession.Begun.self, everyFieldOf: part("beginReply", of: everyField()), "the reply to begin")
    }

    func testEveryFieldOfTheReplyToReadingAnInvitationLinkIsRead() throws {
        try assertSwiftReads(Invitation.LinkReply.self, everyFieldOf: part("invitationFromLinkReply", of: everyField()), "the reply to reading a link")
    }

    func testEveryFieldOfTheReportIsRead() throws {
        let report = try JSONSerialization.jsonObject(with: SharedFixtures.format("report.json"))
        try assertSwiftReads(SessionReport.self, everyFieldOf: report, "the report")
    }

    func testEveryValueOfEachEnumIsTheCoresValue() throws {
        let valuesInSwift: [String: [String]] = [
            "AiFindingLevel": AiFindingLevel.allCases.map(\.rawValue),
            "CameraAndMicrophoneLevel": CameraAndMicrophoneLevel.allCases.map(\.rawValue),
            "DeclaredDeviceKind": DeclaredDeviceKind.allCases.map(\.rawValue),
            "EndedBy": EndedBy.allCases.map(\.rawValue),
            "LinkRefusalReason": LinkRefusalReason.allCases.map(\.rawValue),
            "ObservationLevel": ObservationLevel.allCases.map(\.rawValue),
            "Policy": Policy.allCases.map(\.rawValue),
            "Signature": Signature.allCases.map(\.rawValue),
            "SoftwareDevices": SoftwareDevices.allCases.map(\.rawValue),
            "Usage": Usage.allCases.map(\.rawValue),
        ]
        let valuesInTheCore = try XCTUnwrap(part("everyValueOfEachEnum", of: everyField()) as? [String: [String]])
        XCTAssertEqual(Set(valuesInSwift.keys), Set(valuesInTheCore.keys), "an enum the core and CoreTypes.swift do not both mirror")
        for (name, values) in valuesInTheCore {
            XCTAssertEqual(Set(valuesInSwift[name] ?? []), Set(values), "\(name): CoreTypes.swift and the core have different values")
        }
    }

    func testAFieldTheCoreAddsIsNoticedOnTheWayOutAndOnTheWayBack() throws {
        var withOneMore = try XCTUnwrap(part("observe", "environment", of: everyField()) as? [String: Any])
        withOneMore["canReadSomethingNew"] = true
        XCTAssertEqual(fields(inJSON: withOneMore).subtracting(fields(inJSON: try json(MachineEnvironment.withNothingOutOfView()))), [".canReadSomethingNew"])

        var evidence = try XCTUnwrap(part("evidenceThisSecond", of: everyField()) as? [String: Any])
        evidence["somethingNew"] = [["inside": 1]]
        let read = try JSONDecoder().decode(EvidenceThisSecond.self, from: JSONSerialization.data(withJSONObject: evidence))
        XCTAssertEqual(fields(inJSON: evidence).subtracting(fields(read: read)), [".somethingNew", ".somethingNew[]", ".somethingNew[].inside"])
    }
}
