// SPDX-License-Identifier: AGPL-3.0-only
import CoreAudio

enum DeviceTransport {
    private static let transportTypesOfHardwareThatIsPluggedInOrPaired: Set<UInt32> = [
        kAudioDeviceTransportTypeUSB, kAudioDeviceTransportTypeFireWire, kAudioDeviceTransportTypeThunderbolt,
        kAudioDeviceTransportTypeBluetooth, kAudioDeviceTransportTypeBluetoothLE, kAudioDeviceTransportTypeHDMI,
        kAudioDeviceTransportTypeDisplayPort,
    ]

    static func declaredKind(ofTransportType transportType: UInt32?) -> DeclaredDeviceKind {
        switch transportType {
        case kAudioDeviceTransportTypeBuiltIn: .builtIn
        case kAudioDeviceTransportTypeVirtual: .software
        case kAudioDeviceTransportTypeAggregate: .combined
        case let transportType? where transportTypesOfHardwareThatIsPluggedInOrPaired.contains(transportType): .external
        default: .unknown
        }
    }
}
