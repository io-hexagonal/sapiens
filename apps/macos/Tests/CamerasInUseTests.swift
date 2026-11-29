// SPDX-License-Identifier: AGPL-3.0-only
import CoreAudio
import XCTest

final class CamerasInUseTests: XCTestCase {
    private typealias CameraAsListed = CamerasInUse.CameraAsListed

    private let apples = DeviceProvider(identifier: "com.apple.appleh13camerad", maker: "Apple Inc.", isPartOfTheOperatingSystem: true)
    private let ofAProgram = DeviceProvider(identifier: "com.example.camera-extension", maker: "Example Ltd",
                                            isPartOfTheOperatingSystem: false)

    private func builtInCamera(isRunningSomewhere: Bool? = false) -> CameraAsListed {
        CameraAsListed(transportType: kAudioDeviceTransportTypeBuiltIn, provider: apples,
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

    func testACameraAProgramProvidesIsSentWithItsProviderAndWithItsUseNotKnownBecauseThatWasNeverSeenToReadTruthfully() throws {
        for isRunningSomewhere in [true, false] {
            let ofAProgram = CameraAsListed(transportType: kAudioDeviceTransportTypeVirtual, provider: ofAProgram,
                                            isRunningSomewhere: isRunningSomewhere)
            let cameras = try XCTUnwrap(CamerasInUse.stated(from: [builtInCamera(isRunningSomewhere: true), ofAProgram]))
            XCTAssertEqual(cameras.map(\.isInUse), [true, nil], "the built-in camera keeps its own answer")
            XCTAssertEqual(cameras.map(\.declaredKind), [.builtIn, .software])
            XCTAssertEqual(cameras.last?.provider?.identifier, "com.example.camera-extension")
            XCTAssertEqual(cameras.last?.provider?.isPartOfTheOperatingSystem, false)
        }
    }

    func testACameraWhoseProviderCouldNotBeReadIsSentWithNoProviderAndWithItsUseNotKnown() throws {
        let ofNobodyKnown = CameraAsListed(transportType: kAudioDeviceTransportTypeUSB, provider: nil, isRunningSomewhere: true)
        let cameras = try XCTUnwrap(CamerasInUse.stated(from: [ofNobodyKnown]))
        XCTAssertEqual(cameras.map(\.declaredKind), [.external])
        XCTAssertNil(cameras.first?.provider)
        XCTAssertEqual(cameras.map(\.isInUse), [nil])
    }

    func testACameraThatDoesNotSayWhetherItIsInUseIsNotTakenToBeIdle() throws {
        XCTAssertEqual(try XCTUnwrap(CamerasInUse.stated(from: [builtInCamera(isRunningSomewhere: nil)])).map(\.isInUse), [nil])
    }

    func testACameraWhoseUseIsNotKnownIsWrittenForTheRulesWithANullAndNotLeftOut() throws {
        let camera = Camera(declaredKind: .software, provider: nil, isInUse: nil)
        let written = try XCTUnwrap(JSONSerialization.jsonObject(with: JSONEncoder().encode(camera)) as? [String: Any])
        XCTAssertTrue(written["isInUse"] is NSNull, "\(written)")
        XCTAssertNil(written["provider"])
        let inUse = try XCTUnwrap(JSONSerialization.jsonObject(with: JSONEncoder().encode(builtIn(isInUse: true))) as? [String: Any])
        XCTAssertEqual(inUse["isInUse"] as? Bool, true)
        XCTAssertEqual((inUse["provider"] as? [String: Any])?["identifier"] as? String, "com.apple.appleh13camerad")
    }

    private func builtIn(isInUse: Bool?) -> Camera {
        Camera(declaredKind: .builtIn, provider: apples, isInUse: isInUse)
    }
}
