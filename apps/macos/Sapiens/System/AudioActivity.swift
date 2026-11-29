// SPDX-License-Identifier: AGPL-3.0-only
import AppKit
import CoreAudio

enum AudioActivity {
    struct Reading {
        var usingMicrophone: [String] = []
        var playing: [String] = []
        var soundInputs: [SoundInput]?
    }

    private static let alwaysListeningSystemServices: Set<String> = ["corespeechd"]

    static func canListTheProcessesThatUseSound() -> Bool {
        processesThatUseSound() != nil
    }

    private static func processesThatUseSound() -> [AudioObjectID]? {
        AudioObjectProperties.objectIDs(of: AudioObjectID(kAudioObjectSystemObject), kAudioHardwarePropertyProcessObjectList)
    }

    static func read() -> Reading {
        guard let processes = processesThatUseSound() else { return Reading() }
        var usingMicrophone = Set<String>(), playing = Set<String>()
        var soundInputs: [SoundInput] = []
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
            let devicesInItsOutputList = hasOutputStreamRunning
                ? AudioObjectProperties.objectIDs(of: process, kAudioProcessPropertyDevices, scope: kAudioObjectPropertyScopeOutput)
                : []
            let devicesInItsInputList = AudioObjectProperties
                .objectIDs(of: process, kAudioProcessPropertyDevices, scope: kAudioObjectPropertyScopeInput)?
                .map { device in
                    let isAlsoASoundOutputOfTheApp = devicesInItsOutputList?.contains(device)
                        ?? AudioDeviceReading.hasOutputStreams(device)
                    return AudioDeviceReading.read(device, driver: driversByDevice[device],
                                                   isAlsoASoundOutputOfTheApp: isAlsoASoundOutputOfTheApp)
                }
            soundInputs += SoundInputsOfAnApp.from(devicesInTheInputListOf: name, devicesInItsInputList)
        }
        return Reading(usingMicrophone: usingMicrophone.sorted(), playing: playing.sorted(), soundInputs: soundInputs)
    }

    private static func appName(pid: pid_t) -> String {
        AppIdentity.name(pid: pid) ?? NSRunningApplication(processIdentifier: pid)?.localizedName ?? "Process \(pid)"
    }
}
