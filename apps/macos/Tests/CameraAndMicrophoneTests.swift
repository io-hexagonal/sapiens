// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class CameraAndMicrophoneTests: XCTestCase {
    private func aCallOnDevicesThatProgramsProvide() -> SecondSnapshot {
        var snapshot = SecondSnapshot.quietWithTheNetworkInView()
        snapshot.microphoneApps = ["Meeting"]
        snapshot.soundInputs = [
            SoundInput(app: "Meeting", declaredKind: .software,
                       provider: DeviceProvider(identifier: "com.example.audio", maker: "Example Audio", isPartOfTheOperatingSystem: false)),
            SoundInput(app: "Meeting", declaredKind: .builtIn,
                       provider: DeviceProvider(identifier: "com.apple.audio", maker: "Apple Inc.", isPartOfTheOperatingSystem: true)),
        ]
        snapshot.cameras = [
            Camera(declaredKind: .software,
                   provider: DeviceProvider(identifier: "com.example.camera", maker: nil, isPartOfTheOperatingSystem: false),
                   isInUse: true),
            Camera(declaredKind: .external, provider: nil, isInUse: false),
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
        XCTAssertEqual(report.version, 3)
        let stated = try XCTUnwrap(report.cameraAndMicrophone)
        XCTAssertEqual(stated.cameras.map(\.seen), [
            "A software camera was on, made by com.example.camera",
        ])
        XCTAssertEqual(stated.cameras.first?.measure, "20s")
        XCTAssertEqual(stated.cameras.first?.note?.hasSuffix("this does not show that the face was changed."), true)
        XCTAssertEqual(stated.soundInputs.map(\.app), ["Meeting"])
        XCTAssertEqual(stated.soundInputs.first?.lines.map(\.seen), [
            "Had two microphones at once, one of them software, made by Example Audio",
            "Used the built-in microphone",
        ])
        XCTAssertEqual(stated.soundInputs.first?.lines.map(\.note?.isEmpty), [false, nil])
        XCTAssertEqual(stated.finding, CameraAndMicrophoneFinding(level: .suspected, label: "Worth a closer look",
                                                                  softwareDevices: .cameraAndMicrophone))
        XCTAssertTrue(report.apps.allSatisfy { $0.finding == nil }, "a device raises no finding of an app")
    }

    func testOneKindOfSoftwareDeviceIsTheLowestLevelAndBuiltInDevicesRaiseNone() throws {
        var aSoftwareCameraAlone = SecondSnapshot.quietWithTheNetworkInView()
        aSoftwareCameraAlone.cameras = [
            Camera(declaredKind: .software,
                   provider: DeviceProvider(identifier: "com.example.camera", maker: nil, isPartOfTheOperatingSystem: false),
                   isInUse: true),
        ]
        let ofTheCamera = try concluded(after: 20, of: aSoftwareCameraAlone, environment: .withNothingOutOfView()).concluded
        XCTAssertEqual(ofTheCamera.report.cameraAndMicrophone?.finding,
                       CameraAndMicrophoneFinding(level: .softwareDeviceUse, label: "Software device in use", softwareDevices: .camera))

        var theBuiltInCamera = SecondSnapshot.quietWithTheNetworkInView()
        theBuiltInCamera.cameras = [Camera(declaredKind: .builtIn, provider: nil, isInUse: true)]
        let ofTheBuiltInCamera = try concluded(after: 20, of: theBuiltInCamera, environment: .withNothingOutOfView()).concluded
        XCTAssertNil(ofTheBuiltInCamera.report.cameraAndMicrophone?.finding)
    }

    func testWhatThePersonRunningSapiensIsShownEachSecondHoldsNoCameraOrSoundInput() throws {
        let lastSecond = try concluded(after: 20, of: aCallOnDevicesThatProgramsProvide(), environment: .withNothingOutOfView()).lastSecond
        XCTAssertEqual(lastSecond.notCovered, [])
        let meeting = try XCTUnwrap(lastSecond.apps.first { $0.name == "Meeting" })
        XCTAssertNil(meeting.finding)
        let shown = ([meeting.reason] + meeting.flags + meeting.surfaces.map(\.detail)).joined(separator: " ")
        for word in ["camera", "software microphone", "Example Audio"] {
            XCTAssertFalse(shown.localizedCaseInsensitiveContains(word), "\(word) in: \(shown)")
        }
    }

    func testThePersonRunningSapiensIsShownNoWordOfTheCameraAndMicrophoneLevel() throws {
        let (lastSecond, concluded) = try concluded(after: 20, of: aCallOnDevicesThatProgramsProvide(), environment: .withNothingOutOfView())
        XCTAssertNotNil(concluded.report.cameraAndMicrophone?.finding, "the report the interviewer reads has a level")
        var shown: [String] = lastSecond.apps.flatMap { app -> [String] in
            let findingLabel: [String] = app.finding.map { [$0.label] } ?? []
            return [app.reason, app.usageLabel] + app.flags + app.surfaces.map(\.detail) + findingLabel
        }
        shown += lastSecond.notCovered.flatMap { [$0.what, $0.detail] }
        shown.append(CoverageWording(report: concluded.report).inWords())
        shown += concluded.report.notCovered.flatMap { [$0.what, $0.detail] }
        let wordsOfTheLevel: [String] = CameraAndMicrophoneLevel.allCases.map(\.rawValue)
            + ["Software device in use", "Worth a closer look", "Likely altered camera or voice", "built-in camera and microphone"]
        let allShown = shown.joined(separator: " ")
        for word in wordsOfTheLevel {
            XCTAssertFalse(allShown.localizedCaseInsensitiveContains(word), "\(word) in: \(allShown)")
        }
    }

    func testTheReportOfARehearsalStatesNoCameraAndNoMicrophone() throws {
        let rehearsal = try concluded(after: 20, of: aCallOnDevicesThatProgramsProvide(), environment: .withNothingOutOfView(),
                                      isRehearsal: true).concluded
        XCTAssertEqual(rehearsal.report.cameraAndMicrophone, CameraAndMicrophone(cameras: [], soundInputs: [], programsByName: [], finding: nil))
        let written = String(decoding: rehearsal.reportAsTheCoreWroteIt, as: UTF8.self)
        XCTAssertFalse(written.contains("software camera") || written.contains("Example Audio"), written)
    }

    func testAHostThatCannotReadTheDevicesHasThemListedAsNotCoveredWhileTheSessionRunsAndInItsReport() throws {
        var machine = MachineEnvironment.withNothingOutOfView()
        machine.canReadSoundInputs = false
        machine.canReadCameras = false
        let (lastSecond, concluded) = try concluded(after: 20, of: .quietWithTheNetworkInView(), environment: machine)
        XCTAssertEqual(lastSecond.notCovered.map(\.what), ["Which microphone each app used", "Cameras"])
        XCTAssertEqual(concluded.report.notCovered.map(\.what), ["Which microphone each app used", "Cameras"])
        XCTAssertEqual(concluded.report.cameraAndMicrophone, CameraAndMicrophone(cameras: [], soundInputs: [], programsByName: [], finding: nil))
        XCTAssertEqual(try machine.notCoveredByTheMachine().map(\.what), ["Which microphone each app used", "Cameras"])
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
        XCTAssertEqual(reading.whatCanBeRead, .nothing)
    }

    func testADeviceListThatWasReadSaysSoEvenWhenItIsEmpty() {
        let nothingConnected = CamerasAndSoundInputs.Reading(soundInputs: [], cameras: [])
        XCTAssertEqual(nothingConnected.whatCanBeRead, CamerasAndSoundInputs.WhatCanBeRead(soundInputs: true, cameras: true))
        let onlyCameras = CamerasAndSoundInputs.Reading(soundInputs: nil, cameras: [])
        XCTAssertEqual(onlyCameras.whatCanBeRead, CamerasAndSoundInputs.WhatCanBeRead(soundInputs: false, cameras: true))
    }

    func testAReportOfVersionOneIsStillReadAndHasNoCameraAndMicrophonePart() throws {
        let report = try JSONDecoder().decode(SessionReport.self, from: SharedFixtures.format("report-version-1.json"))
        XCTAssertEqual(report.version, 1)
        XCTAssertNil(report.cameraAndMicrophone)
        XCTAssertEqual(report.apps.map(\.name), ["Helper"])
    }

    func testAReportOfVersionTwoIsStillReadAndItsCameraAndMicrophonePartHasNoLevel() throws {
        let report = try JSONDecoder().decode(SessionReport.self, from: SharedFixtures.format("report-version-2.json"))
        XCTAssertEqual(report.version, 2)
        XCTAssertEqual(report.cameraAndMicrophone?.soundInputs.map(\.app), ["Meeting"])
        XCTAssertNil(report.cameraAndMicrophone?.finding)
    }

    func testAReportOfVersionThreeIsReadWithTheLevelOfItsCameraAndMicrophonePart() throws {
        let report = try JSONDecoder().decode(SessionReport.self, from: SharedFixtures.format("report.json"))
        XCTAssertEqual(report.version, 3)
        XCTAssertEqual(report.cameraAndMicrophone?.soundInputs.map(\.app), ["Meeting"])
        XCTAssertEqual(report.cameraAndMicrophone?.finding,
                       CameraAndMicrophoneFinding(level: .softwareDeviceUse, label: "Software device in use", softwareDevices: .microphone))
    }
}
