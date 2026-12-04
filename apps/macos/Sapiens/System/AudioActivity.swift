// SPDX-License-Identifier: AGPL-3.0-only
import CoreAudio

struct AudioActivity {
    var usingMicrophone: [String] = []
    var playing: [String] = []
    var soundInputs: [SoundInput]?

    private static let alwaysListeningSystemServices: Set<String> = ["corespeechd"]

    static func canListTheProcessesThatUseSound() -> Bool {
        processesThatUseSound() != nil
    }

    private static func processesThatUseSound() -> [AudioObjectID]? {
        AudioObjectProperties.objectIDs(of: AudioObjectID(kAudioObjectSystemObject), kAudioHardwarePropertyProcessObjectList)
    }

    struct ProcessThatUsesSound {
        let object: AudioObjectID
        let pid: pid_t?
        let isUsingMicrophone: Bool
        let isPlaying: Bool
    }

    static func read(naming appOf: (pid_t) -> String?) -> AudioActivity {
        guard let processes = processesThatUseSound() else { return AudioActivity() }
        lazy var driversByDevice = AudioDeviceReading.driversByDevice()
        let usingSound = processes.map { process in
            ProcessThatUsesSound(object: process, pid: AudioObjectProperties.processID(of: process, kAudioProcessPropertyPID),
                                 isUsingMicrophone: AudioObjectProperties.flag(of: process, kAudioProcessPropertyIsRunningInput),
                                 isPlaying: AudioObjectProperties.flag(of: process, kAudioProcessPropertyIsRunningOutput))
        }
        return of(usingSound, naming: appOf) { process in
            let devicesInItsOutputList = process.isPlaying
                ? AudioObjectProperties.objectIDs(of: process.object, kAudioProcessPropertyDevices, scope: kAudioObjectPropertyScopeOutput)
                : []
            return AudioObjectProperties
                .objectIDs(of: process.object, kAudioProcessPropertyDevices, scope: kAudioObjectPropertyScopeInput)?
                .map { device in
                    let isAlsoASoundOutputOfTheApp = devicesInItsOutputList?.contains(device)
                        ?? AudioDeviceReading.hasOutputStreams(device)
                    return AudioDeviceReading.read(device, driver: driversByDevice[device],
                                                   isAlsoASoundOutputOfTheApp: isAlsoASoundOutputOfTheApp)
                }
        }
    }

    static func of(_ processes: [ProcessThatUsesSound], naming appOf: (pid_t) -> String?,
                   devicesInTheInputListOf devices: (ProcessThatUsesSound) -> [SoundInputsOfAnApp.DeviceAsRead]?) -> AudioActivity {
        var usingMicrophone = Set<String>(), playing = Set<String>()
        var soundInputs: [SoundInput] = []
        for process in processes {
            guard process.isUsingMicrophone || process.isPlaying, let pid = process.pid, let name = appOf(pid) else { continue }
            if process.isPlaying { playing.insert(name) }
            guard process.isUsingMicrophone, !alwaysListeningSystemServices.contains(name) else { continue }
            usingMicrophone.insert(name)
            soundInputs += SoundInputsOfAnApp.from(devicesInTheInputListOf: name, devices(process))
        }
        return AudioActivity(usingMicrophone: usingMicrophone.sorted(), playing: playing.sorted(), soundInputs: soundInputs)
    }
}
