// SPDX-License-Identifier: AGPL-3.0-only
enum CamerasAndSoundInputs {
    static let firstMacOSTheReadingsWereSeenWorkingOn = 26

    struct Reading {
        let soundInputs: [SoundInput]?
        let cameras: [Camera]?

        static let ofADeviceListThatCannotBeRead = Reading(soundInputs: nil, cameras: nil)

        var whatCanBeRead: WhatCanBeRead { WhatCanBeRead(soundInputs: soundInputs != nil, cameras: cameras != nil) }
    }

    struct WhatCanBeRead: Equatable {
        let soundInputs: Bool
        let cameras: Bool

        static let nothing = WhatCanBeRead(soundInputs: false, cameras: false)
    }

    static func wereSeenWorking(onMacOS majorVersion: Int) -> Bool {
        majorVersion >= firstMacOSTheReadingsWereSeenWorkingOn
    }
}
