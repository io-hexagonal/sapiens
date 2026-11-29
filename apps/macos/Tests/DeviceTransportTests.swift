// SPDX-License-Identifier: AGPL-3.0-only
import CoreAudio
import XCTest

final class DeviceTransportTests: XCTestCase {
    func testADeviceDeclaresItselfBuiltInSoftwareOrCombinedByItsTransportType() {
        XCTAssertEqual(DeviceTransport.declaredKind(ofTransportType: kAudioDeviceTransportTypeBuiltIn), .builtIn)
        XCTAssertEqual(DeviceTransport.declaredKind(ofTransportType: kAudioDeviceTransportTypeVirtual), .software)
        XCTAssertEqual(DeviceTransport.declaredKind(ofTransportType: kAudioDeviceTransportTypeAggregate), .combined)
    }

    func testHardwareThatIsPluggedInOrPairedDeclaresItselfExternal() {
        for transportType in [kAudioDeviceTransportTypeUSB, kAudioDeviceTransportTypeBluetooth, kAudioDeviceTransportTypeBluetoothLE,
                              kAudioDeviceTransportTypeThunderbolt, kAudioDeviceTransportTypeFireWire, kAudioDeviceTransportTypeHDMI,
                              kAudioDeviceTransportTypeDisplayPort] {
            XCTAssertEqual(DeviceTransport.declaredKind(ofTransportType: transportType), .external, "\(transportType)")
        }
    }

    func testATransportTypeThatWasNotReadOrIsNotKnownIsOfNoKind() {
        XCTAssertEqual(DeviceTransport.declaredKind(ofTransportType: nil), .unknown)
        XCTAssertEqual(DeviceTransport.declaredKind(ofTransportType: kAudioDeviceTransportTypeUnknown), .unknown)
        XCTAssertEqual(DeviceTransport.declaredKind(ofTransportType: 0x7a7a7a7a), .unknown)
    }

    func testAPhoneUsedAsADeviceIsOfNoKindUntilThatReadingHasBeenSeenOnAMac() {
        for transportType in [kAudioDeviceTransportTypeContinuityCaptureWired, kAudioDeviceTransportTypeContinuityCaptureWireless] {
            XCTAssertEqual(DeviceTransport.declaredKind(ofTransportType: transportType), .unknown, "\(transportType)")
        }
    }
}
