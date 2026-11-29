// SPDX-License-Identifier: AGPL-3.0-only
import CoreAudio

enum AudioDeviceReading {
    static func driversByDevice() -> [AudioObjectID: String] {
        let system = AudioObjectID(kAudioObjectSystemObject)
        var driversByDevice: [AudioObjectID: String] = [:]
        for plugIn in AudioObjectProperties.objectIDs(of: system, kAudioHardwarePropertyPlugInList) ?? [] {
            guard let driver = AudioObjectProperties.text(of: plugIn, kAudioPlugInPropertyBundleID), !driver.isEmpty else { continue }
            for device in AudioObjectProperties.objectIDs(of: plugIn, kAudioPlugInPropertyDeviceList) ?? [] {
                driversByDevice[device] = driver
            }
        }
        return driversByDevice
    }

    static func hasOutputStreams(_ device: AudioObjectID) -> Bool {
        AudioObjectProperties.objectIDs(of: device, kAudioDevicePropertyStreams, scope: kAudioObjectPropertyScopeOutput)?.isEmpty == false
    }

    static func read(_ device: AudioObjectID, driver: String?, isAlsoASoundOutputOfTheApp: Bool) -> SoundInputsOfAnApp.DeviceAsRead {
        let inputStreams = AudioObjectProperties.objectIDs(of: device, kAudioDevicePropertyStreams, scope: kAudioObjectPropertyScopeInput)
        let provider = driver.map { driver in
            DeviceProvider(identifier: driver, maker: AudioObjectProperties.text(of: device, kAudioObjectPropertyManufacturer),
                           isPartOfTheOperatingSystem: DeviceProviderProgram.isPartOfTheOperatingSystem(soundDriver: driver))
        }
        return SoundInputsOfAnApp.DeviceAsRead(transportType: AudioObjectProperties.number(of: device, kAudioDevicePropertyTransportType),
                                                     hasInputStreams: inputStreams.map { !$0.isEmpty }, provider: provider,
                                               isAlsoASoundOutputOfTheApp: isAlsoASoundOutputOfTheApp)
    }
}
