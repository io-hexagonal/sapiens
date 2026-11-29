// SPDX-License-Identifier: AGPL-3.0-only
enum SoundInputsOfAnApp {
    struct DeviceAsRead {
        var transportType: UInt32?
        var hasInputStreams: Bool?
        var provider: DeviceProvider?
        var isAlsoASoundOutputOfTheApp = false
    }

    static func from(devicesInTheInputListOf app: String, _ devices: [DeviceAsRead]?) -> [SoundInput] {
        let oneOfAKindThatCouldNotBeRead = SoundInput(app: app, declaredKind: .unknown, provider: nil)
        guard let devices else { return [oneOfAKindThatCouldNotBeRead] }
        guard !devices.isEmpty else { return [] }
        let thatAreOrMayBeSoundInputs = devices.filter { $0.hasInputStreams != false }
        guard !thatAreOrMayBeSoundInputs.isEmpty else { return [oneOfAKindThatCouldNotBeRead] }
        return thatAreOrMayBeSoundInputs.map { device in
            guard device.hasInputStreams == true else { return oneOfAKindThatCouldNotBeRead }
            return SoundInput(app: app, declaredKind: DeviceTransport.declaredKind(ofTransportType: device.transportType),
                              provider: device.provider, isAlsoASoundOutputOfTheApp: device.isAlsoASoundOutputOfTheApp)
        }
    }
}
