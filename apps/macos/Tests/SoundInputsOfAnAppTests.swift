// SPDX-License-Identifier: AGPL-3.0-only
import CoreAudio
import XCTest

final class SoundInputsOfAnAppTests: XCTestCase {
    private typealias DeviceAsRead = SoundInputsOfAnApp.DeviceAsRead

    private let apples = DeviceProvider(identifier: "com.apple.audio.MacAudio", maker: "Apple Inc.", isPartOfTheOperatingSystem: true)
    private let ofAProgram = DeviceProvider(identifier: "audio.existential.BlackHole2ch", maker: "Existential Audio Inc.",
                                            isPartOfTheOperatingSystem: false)

    private var builtInMicrophone: DeviceAsRead {
        DeviceAsRead(transportType: kAudioDeviceTransportTypeBuiltIn, hasInputStreams: true, provider: apples)
    }

    private var speakers: DeviceAsRead {
        DeviceAsRead(transportType: kAudioDeviceTransportTypeBuiltIn, hasInputStreams: false, provider: apples)
    }

    private var deviceOfAProgram: DeviceAsRead {
        DeviceAsRead(transportType: kAudioDeviceTransportTypeVirtual, hasInputStreams: true, provider: ofAProgram)
    }

    private func kindsAndProviders(_ devices: [SoundInput]) -> [String] {
        devices.map { "\($0.app): \($0.declaredKind.rawValue) by \($0.provider?.identifier ?? "nobody known")" }
    }

    func testEachSoundInputOfAnAppIsSentWithTheKindItDeclaresAndItsProvider() {
        let devices = SoundInputsOfAnApp.from(devicesInTheInputListOf: "Meeting", [builtInMicrophone])
        XCTAssertEqual(kindsAndProviders(devices), ["Meeting: builtIn by com.apple.audio.MacAudio"])
        XCTAssertEqual(devices.first?.provider?.maker, "Apple Inc.")
        XCTAssertEqual(devices.first?.provider?.isPartOfTheOperatingSystem, true)
    }

    func testTheSpeakersThatVoiceProcessingPutsInAnInputListAreNotASoundInput() {
        let devices = SoundInputsOfAnApp.from(devicesInTheInputListOf: "Meeting", [builtInMicrophone, speakers])
        XCTAssertEqual(kindsAndProviders(devices), ["Meeting: builtIn by com.apple.audio.MacAudio"])
    }

    func testTheSystemNamesThePartsOfACombinedDeviceSoEachPartIsSent() {
        let devices = SoundInputsOfAnApp.from(devicesInTheInputListOf: "Meeting", [deviceOfAProgram, builtInMicrophone, speakers])
        XCTAssertEqual(kindsAndProviders(devices), [
            "Meeting: software by audio.existential.BlackHole2ch",
            "Meeting: builtIn by com.apple.audio.MacAudio",
        ])
    }

    func testACombinedDeviceThatIsNamedItselfIsSentAsCombinedAndNeverAsItsParts() {
        let combined = DeviceAsRead(transportType: kAudioDeviceTransportTypeAggregate, hasInputStreams: true)
        let devices = SoundInputsOfAnApp.from(devicesInTheInputListOf: "Meeting", [combined])
        XCTAssertEqual(kindsAndProviders(devices), ["Meeting: combined by nobody known"])
    }

    func testADeviceThatIsAmongTheSoundOutputsOfTheAppTooIsSentAsSuchAndTheRulesDecideWhatThatMakesIt() {
        var playedInto = deviceOfAProgram
        playedInto.isAlsoASoundOutputOfTheApp = true
        let devices = SoundInputsOfAnApp.from(devicesInTheInputListOf: "Meeting", [builtInMicrophone, playedInto])
        XCTAssertEqual(kindsAndProviders(devices), [
            "Meeting: builtIn by com.apple.audio.MacAudio",
            "Meeting: software by audio.existential.BlackHole2ch",
        ])
        XCTAssertEqual(devices.map(\.isAlsoASoundOutputOfTheApp), [false, true])
    }

    func testASoundInputThatIsAnOutputTooIsWrittenForTheRulesWithThatFact() throws {
        let input = SoundInput(app: "Meeting", declaredKind: .software, provider: ofAProgram, isAlsoASoundOutputOfTheApp: true)
        let written = try XCTUnwrap(JSONSerialization.jsonObject(with: JSONEncoder().encode(input)) as? [String: Any])
        XCTAssertEqual(written["isAlsoASoundOutputOfTheApp"] as? Bool, true)
        XCTAssertEqual(Set(written.keys), ["app", "declaredKind", "provider", "isAlsoASoundOutputOfTheApp"], "no name of a device is sent")
    }

    func testAnInputListThatCouldNotBeReadIsOneSoundInputOfNoKnownKind() {
        let devices = SoundInputsOfAnApp.from(devicesInTheInputListOf: "Meeting", nil)
        XCTAssertEqual(kindsAndProviders(devices), ["Meeting: unknown by nobody known"])
    }

    func testAnEmptyInputListIsSentAsNoSoundInputAndTheRulesCountHowLongTheAppListenedWithNone() {
        XCTAssertEqual(kindsAndProviders(SoundInputsOfAnApp.from(devicesInTheInputListOf: "Meeting", [])), [])
    }

    func testAListeningAppWhoseListHoldsNoDeviceWithSoundInputHasOneOfNoKnownKind() {
        let devices = SoundInputsOfAnApp.from(devicesInTheInputListOf: "Meeting", [speakers])
        XCTAssertEqual(kindsAndProviders(devices), ["Meeting: unknown by nobody known"])
    }

    func testADeviceWhoseStreamsCouldNotBeReadIsOfNoKnownKindAndNotGivenTheKindItDeclares() {
        var unread = deviceOfAProgram
        unread.hasInputStreams = nil
        let devices = SoundInputsOfAnApp.from(devicesInTheInputListOf: "Meeting", [unread, builtInMicrophone])
        XCTAssertEqual(kindsAndProviders(devices), ["Meeting: unknown by nobody known", "Meeting: builtIn by com.apple.audio.MacAudio"])
    }
}
