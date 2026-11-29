// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class CameraAndMicrophoneTests: XCTestCase {
    private func aCallOnDevicesThatProgramsProvide() -> SecondSnapshot {
        var snapshot = SecondSnapshot.quietWithTheNetworkInView()
        snapshot.microphoneApps = ["Meeting"]
        snapshot.soundInputs = [
            SoundInput(app: "Meeting", declaredKind: .software,
                             provider: DeviceProvider(identifier: "com.example.audio", maker: "Example Audio", isPartOfTheOperatingSystem: false),
                             name: "Loopback", isPartOfACombinedDevice: true),
            SoundInput(app: "Meeting", declaredKind: .builtIn,
                             provider: DeviceProvider(identifier: "com.apple.audio", maker: "Apple Inc.", isPartOfTheOperatingSystem: true),
                             name: "Robin's Microphone", isPartOfACombinedDevice: true),
        ]
        snapshot.cameras = [
            Camera(declaredKind: .software,
                   provider: DeviceProvider(identifier: "com.example.camera", maker: nil, isPartOfTheOperatingSystem: false),
                   name: "Robin's Camera", isInUse: true),
            Camera(declaredKind: .external, provider: nil, name: nil, isInUse: false),
        ]
        return snapshot
    }

    private func concluded(after seconds: Int, of snapshot: SecondSnapshot, environment: MachineEnvironment,
                           isRehearsal: Bool = false) throws -> (lastSecond: EvidenceThisSecond, concluded: CoreSession.ConcludedSession) {
        let session = CoreSession(writtenBy: .example)
        try session.begin(invitation: .example(), startedAt: Date(timeIntervalSince1970: 0), isRehearsal: isRehearsal)
        var evidence = EvidenceThisSecond(apps: [], notCovered: [], originsWanted: [])
        for _ in 0..<seconds {
            evidence = try session.learnOrigins(wantedIn: session.observe(snapshot, environment: environment)) { _ in Origin(signature: .developer) }
        }
        return (evidence, try session.conclude(endedAt: Date(timeIntervalSince1970: TimeInterval(seconds)), endedBy: .schedule))
    }

    func testEveryFieldOfASoundInputAndACameraIsUnderstoodAndStatedInTheReportAsAFact() throws {
        let concluded = try concluded(after: 20, of: aCallOnDevicesThatProgramsProvide(), environment: .withNothingOutOfView()).concluded
        let report = concluded.report
        XCTAssertFalse(String(decoding: concluded.reportAsTheCoreWroteIt, as: UTF8.self).contains("Robin"),
                       "the name of a device is written only when the rules list it")
        XCTAssertEqual(report.version, 2)
        let stated = try XCTUnwrap(report.cameraAndMicrophone)
        XCTAssertEqual(stated.cameras.map(\.seen), [
            "A camera provided by a program was in use on this computer during the session: a device provided by com.example.camera. "
                + "Which app read it is not known.",
        ])
        XCTAssertEqual(stated.cameras.first?.measure, "20s")
        XCTAssertEqual(stated.cameras.first?.note?.hasSuffix("this does not show that the face was changed."), true)
        XCTAssertEqual(stated.soundInputs.map(\.app), ["Meeting"])
        XCTAssertEqual(stated.soundInputs.first?.lines.map(\.seen), [
            "Had a sound input provided by a program, alongside another sound input, through a combined device: Loopback (Example Audio)",
            "Had the built-in microphone as a sound input, through a combined device",
        ])
        XCTAssertEqual(stated.soundInputs.first?.lines.map(\.note?.isEmpty), [false, nil])
        XCTAssertTrue(report.apps.allSatisfy { $0.finding == nil }, "a device raises no finding")
    }

    func testWhatThePersonRunningSapiensIsShownEachSecondHoldsNoCameraOrSoundInput() throws {
        let lastSecond = try concluded(after: 20, of: aCallOnDevicesThatProgramsProvide(), environment: .withNothingOutOfView()).lastSecond
        XCTAssertEqual(lastSecond.notCovered, [])
        let meeting = try XCTUnwrap(lastSecond.apps.first { $0.name == "Meeting" })
        XCTAssertNil(meeting.finding)
        let shown = ([meeting.reason] + meeting.flags + meeting.surfaces.map(\.detail)).joined(separator: " ")
        for word in ["camera", "provided by a program", "Loopback", "Example Audio"] {
            XCTAssertFalse(shown.localizedCaseInsensitiveContains(word), "\(word) in: \(shown)")
        }
    }

    func testTheReportOfARehearsalStatesNoCameraAndNoMicrophone() throws {
        let rehearsal = try concluded(after: 20, of: aCallOnDevicesThatProgramsProvide(), environment: .withNothingOutOfView(),
                                      isRehearsal: true).concluded
        XCTAssertEqual(rehearsal.report.cameraAndMicrophone, CameraAndMicrophone(cameras: [], soundInputs: []))
        let written = String(decoding: rehearsal.reportAsTheCoreWroteIt, as: UTF8.self)
        XCTAssertFalse(written.contains("provided by a program") || written.contains("Loopback"), written)
    }

    func testAHostThatCannotReadTheDevicesHasThemListedAsNotCoveredWhileTheSessionRunsAndInItsReport() throws {
        var machine = MachineEnvironment.withNothingOutOfView()
        machine.canReadSoundInputs = false
        machine.canReadCameras = false
        let (lastSecond, concluded) = try concluded(after: 20, of: .quietWithTheNetworkInView(), environment: machine)
        XCTAssertEqual(lastSecond.notCovered.map(\.what), ["Where each app's sound input comes from", "Cameras"])
        XCTAssertEqual(concluded.report.notCovered.map(\.what), ["Where each app's sound input comes from", "Cameras"])
        XCTAssertEqual(concluded.report.cameraAndMicrophone, CameraAndMicrophone(cameras: [], soundInputs: []))
        XCTAssertEqual(try machine.notCoveredByTheMachine().map(\.what), ["Where each app's sound input comes from", "Cameras"])
    }

    func testTheReadingsAreTakenOnlyOnTheMacOSTheyWereSeenWorkingOn() {
        XCTAssertFalse(CamerasAndSoundInputs.wereSeenWorking(onMacOS: 15))
        XCTAssertFalse(CamerasAndSoundInputs.wereSeenWorking(onMacOS: CamerasAndSoundInputs.firstMacOSTheReadingsWereSeenWorkingOn - 1))
        XCTAssertTrue(CamerasAndSoundInputs.wereSeenWorking(onMacOS: CamerasAndSoundInputs.firstMacOSTheReadingsWereSeenWorkingOn))
        XCTAssertEqual(CamerasAndSoundInputs.firstMacOSTheReadingsWereSeenWorkingOn, 26)
    }

    func testADeviceListThatCannotBeReadSaysSoForBothAndInventsNoDevice() {
        let reading = CamerasAndSoundInputs.Reading.ofADeviceListThatCannotBeRead
        XCTAssertNil(reading.soundInputs)
        XCTAssertNil(reading.cameras)
        XCTAssertFalse(reading.canReadSoundInputs)
        XCTAssertFalse(reading.canReadCameras)
    }

    func testADeviceListThatWasReadSaysSoEvenWhenItIsEmpty() {
        let nothingConnected = CamerasAndSoundInputs.Reading(soundInputs: [], cameras: [])
        XCTAssertTrue(nothingConnected.canReadSoundInputs && nothingConnected.canReadCameras)
        let onlyCameras = CamerasAndSoundInputs.Reading(soundInputs: nil, cameras: [])
        XCTAssertFalse(onlyCameras.canReadSoundInputs)
        XCTAssertTrue(onlyCameras.canReadCameras)
    }

    func testAReportOfVersionOneIsStillReadAndHasNoCameraAndMicrophonePart() throws {
        let report = try JSONDecoder().decode(SessionReport.self, from: SharedFixtures.format("report-version-1.json"))
        XCTAssertEqual(report.version, 1)
        XCTAssertNil(report.cameraAndMicrophone)
        XCTAssertEqual(report.apps.map(\.name), ["Helper"])
        let ofVersionTwo = try JSONDecoder().decode(SessionReport.self, from: SharedFixtures.format("report.json"))
        XCTAssertEqual(ofVersionTwo.version, 2)
        XCTAssertEqual(ofVersionTwo.cameraAndMicrophone?.soundInputs.map(\.app), ["Meeting"])
    }
}
