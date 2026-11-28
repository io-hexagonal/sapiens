// SPDX-License-Identifier: AGPL-3.0-only
import AppKit
import CoreAudio
import CoreMediaIO

/// Records when apps use the microphone, play audio, or when the camera is on.
/// Only reads on/off status from the system. It never opens the devices, so it captures
/// no audio or video and needs no permission.
///  - Microphone and audio playback come from the system's per-app audio list, so each
///    record names the app.
///  - The camera has no per-app list; it is recorded as on/off for the whole machine.
final class MediaDeviceCollector: Collector {
    /// A short gap (a pause between songs, a notification sound) doesn't end a record.
    private static let gracePeriod: TimeInterval = 6

    private struct Key: Hashable {
        let device: DeviceUsage.Device
        let appName: String?
    }

    private let store: ActivityStore
    private var timer: Timer?
    /// Open `DeviceUsage` record per device + app, and when it was last seen active.
    private var open: [Key: (id: UUID, lastActive: Date)] = [:]

    init(store: ActivityStore) {
        self.store = store
    }

    func start() {
        timer = Timer.repeating(every: 2) { [weak self] in self?.poll() }
        poll()
    }

    func stop() {
        timer?.invalidate()
        timer = nil
        open.keys.forEach { close($0) }
    }

    private func poll() {
        let now = Date()
        let audio = Self.audioActivity()
        var active = Set(audio.recording.map { Key(device: .microphone, appName: $0) })
        active.formUnion(audio.playing.map { Key(device: .audioOutput, appName: $0) })
        if Self.cameraInUse { active.insert(Key(device: .camera, appName: nil)) }

        for key in active {
            if open[key] != nil {
                open[key]?.lastActive = now
            } else {
                let usage = DeviceUsage(device: key.device, start: now, appName: key.appName)
                store.deviceUsage.append(usage)
                open[key] = (usage.id, now)
            }
        }
        for (key, record) in open where !active.contains(key) && now.timeIntervalSince(record.lastActive) >= Self.gracePeriod {
            close(key)
        }
    }

    /// Ends the record at the moment the device was last seen active.
    private func close(_ key: Key) {
        guard let record = open.removeValue(forKey: key) else { return }
        if let index = store.deviceUsage.firstIndex(where: { $0.id == record.id }) {
            store.deviceUsage[index].end = max(record.lastActive, store.deviceUsage[index].start)
        }
    }

    // MARK: Microphone and audio playback, per app (CoreAudio process list)

    /// System services that hold the microphone open without the user doing anything (e.g. "Hey Siri").
    private static let ignoredRecorders: Set<String> = ["corespeechd"]

    /// Names of the apps currently capturing from an input device, and of those with audio output running.
    /// "Playing" means the app has an active output stream; a few apps keep one open while silent.
    static func audioActivity() -> (recording: [String], playing: [String]) {
        var recording = Set<String>(), playing = Set<String>()
        for process in audioObjectIDs(AudioObjectID(kAudioObjectSystemObject), kAudioHardwarePropertyProcessObjectList) {
            let isRecording = audioFlag(process, kAudioProcessPropertyIsRunningInput)
            let isPlaying = audioFlag(process, kAudioProcessPropertyIsRunningOutput)
            guard isRecording || isPlaying else { continue }

            var address = audioAddress(kAudioProcessPropertyPID)
            var pid: pid_t = 0
            var size = UInt32(MemoryLayout<pid_t>.size)
            guard AudioObjectGetPropertyData(process, &address, 0, nil, &size, &pid) == noErr, pid > 0 else { continue }

            let name = appName(pid: pid)
            if isRecording, !ignoredRecorders.contains(name) { recording.insert(name) }
            if isPlaying { playing.insert(name) }
        }
        return (recording.sorted(), playing.sorted())
    }

    static var microphoneInUse: Bool { !audioActivity().recording.isEmpty }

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

    // MARK: Camera (CoreMediaIO)

    static var cameraInUse: Bool {
        cameraDeviceIDs().contains { cameraIsRunning($0) }
    }

    private static func cameraAddress(_ selector: Int) -> CMIOObjectPropertyAddress {
        CMIOObjectPropertyAddress(mSelector: CMIOObjectPropertySelector(selector),
                                  mScope: CMIOObjectPropertyScope(kCMIOObjectPropertyScopeGlobal),
                                  mElement: CMIOObjectPropertyElement(kCMIOObjectPropertyElementMain))
    }

    private static func cameraDeviceIDs() -> [CMIODeviceID] {
        var address = cameraAddress(kCMIOHardwarePropertyDevices)
        let system = CMIOObjectID(kCMIOObjectSystemObject)
        var size: UInt32 = 0
        guard CMIOObjectGetPropertyDataSize(system, &address, 0, nil, &size) == noErr, size > 0 else { return [] }
        var ids = [CMIODeviceID](repeating: 0, count: Int(size) / MemoryLayout<CMIODeviceID>.size)
        var used: UInt32 = 0
        guard CMIOObjectGetPropertyData(system, &address, 0, nil, size, &used, &ids) == noErr else { return [] }
        return ids
    }

    private static func cameraIsRunning(_ device: CMIODeviceID) -> Bool {
        var address = cameraAddress(kCMIODevicePropertyDeviceIsRunningSomewhere)
        var value: UInt32 = 0
        var used: UInt32 = 0
        let size = UInt32(MemoryLayout<UInt32>.size)
        return CMIOObjectGetPropertyData(device, &address, 0, nil, size, &used, &value) == noErr && value != 0
    }
}
