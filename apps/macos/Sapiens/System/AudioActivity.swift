// SPDX-License-Identifier: AGPL-3.0-only
import AppKit
import CoreAudio

enum AudioActivity {
    struct Reading {
        var usingMicrophone: [String] = []
        var playing: [String] = []
        var microphoneDevices: [MicrophoneDevice]?
    }

    private static let alwaysListeningSystemServices: Set<String> = ["corespeechd"]

    static func read() -> Reading {
        let system = AudioObjectID(kAudioObjectSystemObject)
        guard let processes = AudioObjectProperties.objectIDs(of: system, kAudioHardwarePropertyProcessObjectList) else { return Reading() }
        var usingMicrophone = Set<String>(), playing = Set<String>()
        var microphoneDevices: [MicrophoneDevice] = []
        lazy var driversByDevice = AudioDeviceReading.driversByDevice()
        for process in processes {
            let isUsingMicrophone = AudioObjectProperties.flag(of: process, kAudioProcessPropertyIsRunningInput)
            let hasOutputStreamRunning = AudioObjectProperties.flag(of: process, kAudioProcessPropertyIsRunningOutput)
            guard isUsingMicrophone || hasOutputStreamRunning,
                  let pid = AudioObjectProperties.processID(of: process, kAudioProcessPropertyPID) else { continue }

            let name = appName(pid: pid)
            if hasOutputStreamRunning { playing.insert(name) }
            guard isUsingMicrophone, !alwaysListeningSystemServices.contains(name) else { continue }
            usingMicrophone.insert(name)
            let devicesInItsInputList = AudioObjectProperties
                .objectIDs(of: process, kAudioProcessPropertyDevices, scope: kAudioObjectPropertyScopeInput)?
                .map { AudioDeviceReading.read($0, driver: driversByDevice[$0]) }
            microphoneDevices += MicrophoneDevicesOfAnApp.from(devicesInTheInputListOf: name, devicesInItsInputList)
        }
        return Reading(usingMicrophone: usingMicrophone.sorted(), playing: playing.sorted(), microphoneDevices: microphoneDevices)
    }

    private static func appName(pid: pid_t) -> String {
        AppIdentity.name(pid: pid) ?? NSRunningApplication(processIdentifier: pid)?.localizedName ?? "Process \(pid)"
    }
}
