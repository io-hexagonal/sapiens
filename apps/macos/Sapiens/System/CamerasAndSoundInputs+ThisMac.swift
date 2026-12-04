// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

extension CamerasAndSoundInputs {
    private static var wereSeenWorkingOnThisMac: Bool {
        wereSeenWorking(onMacOS: ProcessInfo.processInfo.operatingSystemVersion.majorVersion)
    }

    static func read(audio: AudioActivity) -> Reading {
        guard wereSeenWorkingOnThisMac else { return .ofADeviceListThatCannotBeRead }
        return Reading(soundInputs: audio.soundInputs, cameras: CamerasInUse.stated(from: CameraList.read()))
    }

    static func whatCanBeReadWithoutReadingAnyDevice() -> WhatCanBeRead {
        guard wereSeenWorkingOnThisMac else { return .nothing }
        return WhatCanBeRead(canReadSoundInputs: AudioActivity.canListTheProcessesThatUseSound(), canReadCameras: CameraList.canBeListed())
    }
}
