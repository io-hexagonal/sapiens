// SPDX-License-Identifier: AGPL-3.0-only
import AppKit
import CoreAudio

enum AudioActivity {
    private static let alwaysListeningSystemServices: Set<String> = ["corespeechd"]

    static func read() -> (usingMicrophone: [String], playing: [String]) {
        var usingMicrophone = Set<String>(), playing = Set<String>()
        for process in audioObjectIDs(AudioObjectID(kAudioObjectSystemObject), kAudioHardwarePropertyProcessObjectList) {
            let isUsingMicrophone = audioFlag(process, kAudioProcessPropertyIsRunningInput)
            let hasOutputStreamRunning = audioFlag(process, kAudioProcessPropertyIsRunningOutput)
            guard isUsingMicrophone || hasOutputStreamRunning else { continue }

            var address = audioAddress(kAudioProcessPropertyPID)
            var pid: pid_t = 0
            var size = UInt32(MemoryLayout<pid_t>.size)
            guard AudioObjectGetPropertyData(process, &address, 0, nil, &size, &pid) == noErr, pid > 0 else { continue }

            let name = appName(pid: pid)
            if isUsingMicrophone, !alwaysListeningSystemServices.contains(name) { usingMicrophone.insert(name) }
            if hasOutputStreamRunning { playing.insert(name) }
        }
        return (usingMicrophone.sorted(), playing.sorted())
    }

    private static func appName(pid: pid_t) -> String {
        AppIdentity.name(pid: pid) ?? NSRunningApplication(processIdentifier: pid)?.localizedName ?? "Process \(pid)"
    }

    private static func audioAddress(_ selector: AudioObjectPropertySelector) -> AudioObjectPropertyAddress {
        AudioObjectPropertyAddress(mSelector: selector, mScope: kAudioObjectPropertyScopeGlobal,
                                   mElement: kAudioObjectPropertyElementMain)
    }

    private static func audioObjectIDs(_ object: AudioObjectID, _ selector: AudioObjectPropertySelector) -> [AudioObjectID] {
        var address = audioAddress(selector)
        var size: UInt32 = 0
        guard AudioObjectGetPropertyDataSize(object, &address, 0, nil, &size) == noErr, size > 0 else { return [] }
        var ids = [AudioObjectID](repeating: 0, count: Int(size) / MemoryLayout<AudioObjectID>.size)
        guard AudioObjectGetPropertyData(object, &address, 0, nil, &size, &ids) == noErr else { return [] }
        return ids
    }

    private static func audioFlag(_ object: AudioObjectID, _ selector: AudioObjectPropertySelector) -> Bool {
        var address = audioAddress(selector)
        var value: UInt32 = 0
        var size = UInt32(MemoryLayout<UInt32>.size)
        return AudioObjectGetPropertyData(object, &address, 0, nil, &size, &value) == noErr && value != 0
    }
}
