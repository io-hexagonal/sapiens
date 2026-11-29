// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

extension CameraAndMicrophoneDevices {
    static func read(audio: AudioActivity.Reading = AudioActivity.read()) -> Reading {
        guard wereSeenWorking(onMacOS: ProcessInfo.processInfo.operatingSystemVersion.majorVersion) else {
            return .ofADeviceListThatCannotBeRead
        }
        return Reading(microphoneDevices: audio.microphoneDevices, cameras: CamerasInUse.stated(from: CameraList.read()))
    }
}
