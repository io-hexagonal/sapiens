// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

extension CamerasAndSoundInputs {
    static func read(audio: AudioActivity.Reading = AudioActivity.read()) -> Reading {
        guard wereSeenWorking(onMacOS: ProcessInfo.processInfo.operatingSystemVersion.majorVersion) else {
            return .ofADeviceListThatCannotBeRead
        }
        return Reading(soundInputs: audio.soundInputs, cameras: CamerasInUse.stated(from: CameraList.read()))
    }
}
