// SPDX-License-Identifier: AGPL-3.0-only
enum MicrophoneDevicesOfAnApp {
    struct DeviceAsRead {
        var transportType: UInt32?
        var hasInputStreams: Bool?
        var name: String?
        var provider: DeviceProvider?
    }

    static func from(devicesInTheInputListOf app: String, _ devices: [DeviceAsRead]?) -> [MicrophoneDevice] {
        let oneOfAKindThatCouldNotBeRead = MicrophoneDevice(app: app, declaredKind: .unknown, provider: nil, name: nil)
        guard let devices else { return [oneOfAKindThatCouldNotBeRead] }
        guard !devices.isEmpty else { return [] }
        let thatAreOrMayBeSoundInputs = devices.filter { $0.hasInputStreams != false }
        guard !thatAreOrMayBeSoundInputs.isEmpty else { return [oneOfAKindThatCouldNotBeRead] }
        return thatAreOrMayBeSoundInputs.map { device in
            guard device.hasInputStreams == true else { return oneOfAKindThatCouldNotBeRead }
            return MicrophoneDevice(app: app, declaredKind: DeviceTransport.declaredKind(ofTransportType: device.transportType),
                                    provider: device.provider, name: device.name)
        }
    }
}
