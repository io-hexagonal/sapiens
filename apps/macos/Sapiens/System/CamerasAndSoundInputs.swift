// SPDX-License-Identifier: AGPL-3.0-only
enum CamerasAndSoundInputs {
    static let firstMacOSTheReadingsWereSeenWorkingOn = 26

    struct Reading {
        let soundInputs: [SoundInput]?
        let cameras: [Camera]?

        static let ofADeviceListThatCannotBeRead = Reading(soundInputs: nil, cameras: nil)

        var whatCanBeRead: WhatCanBeRead { WhatCanBeRead(canReadSoundInputs: soundInputs != nil, canReadCameras: cameras != nil) }
    }

    struct WhatCanBeRead: Equatable {
        let canReadSoundInputs: Bool
        let canReadCameras: Bool

        static let nothing = WhatCanBeRead(canReadSoundInputs: false, canReadCameras: false)
    }

    static func wereSeenWorking(onMacOS majorVersion: Int) -> Bool {
        majorVersion >= firstMacOSTheReadingsWereSeenWorkingOn
    }
}
