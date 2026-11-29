// SPDX-License-Identifier: AGPL-3.0-only
import CoreAudio
import XCTest

final class CamerasInUseTests: XCTestCase {
    private typealias CameraAsListed = CamerasInUse.CameraAsListed

    private let apples = DeviceProvider(identifier: "com.apple.appleh13camerad", maker: "Apple Inc.", isPartOfTheOperatingSystem: true)
    private let ofAProgram = DeviceProvider(identifier: "com.example.camera-extension", maker: "Example Ltd",
                                            isPartOfTheOperatingSystem: false)

    private func builtInCamera(isRunningSomewhere: Bool? = false) -> CameraAsListed {
        CameraAsListed(transportType: kAudioDeviceTransportTypeBuiltIn, name: "FaceTime HD Camera", provider: apples,
                       isRunningSomewhere: isRunningSomewhere)
    }

    func testACameraTheOperatingSystemProvidesIsSentWithTheKindItDeclaresItsProviderAndWhetherItIsInUse() throws {
        let cameras = try XCTUnwrap(CamerasInUse.stated(from: [builtInCamera(isRunningSomewhere: true)]))
        XCTAssertEqual(cameras.map(\.declaredKind), [.builtIn])
        XCTAssertEqual(cameras.map(\.isInUse), [true])
        XCTAssertEqual(cameras.first?.provider?.identifier, "com.apple.appleh13camerad")
        XCTAssertEqual(cameras.first?.provider?.isPartOfTheOperatingSystem, true)
        XCTAssertEqual(try XCTUnwrap(CamerasInUse.stated(from: [builtInCamera()])).map(\.isInUse), [false])
    }

    func testAMacWithNoCameraHasACameraListThatWasReadAndIsEmpty() throws {
        XCTAssertEqual(try XCTUnwrap(CamerasInUse.stated(from: [])).count, 0)
    }

    func testACameraListThatCouldNotBeReadIsNotAnEmptyOne() {
        XCTAssertNil(CamerasInUse.stated(from: nil))
    }

    func testWhileACameraAProgramProvidesIsThereTheCamerasCannotBeReadBecauseItsUseWasNeverSeenToReadTruthfully() {
        for isRunningSomewhere in [true, false] {
            let ofAProgram = CameraAsListed(transportType: kAudioDeviceTransportTypeVirtual, name: "Example Camera", provider: ofAProgram,
                                            isRunningSomewhere: isRunningSomewhere)
            XCTAssertNil(CamerasInUse.stated(from: [builtInCamera(isRunningSomewhere: true), ofAProgram]))
        }
    }

    func testACameraWhoseProviderCouldNotBeReadIsNeverSentAsACameraOfEitherKind() {
        let ofNobodyKnown = CameraAsListed(transportType: kAudioDeviceTransportTypeUSB, name: "Camera", provider: nil, isRunningSomewhere: true)
        XCTAssertNil(CamerasInUse.stated(from: [ofNobodyKnown]))
    }

    func testACameraThatDoesNotSayWhetherItIsInUseIsNotTakenToBeIdle() {
        XCTAssertNil(CamerasInUse.stated(from: [builtInCamera(isRunningSomewhere: nil)]))
    }
}
