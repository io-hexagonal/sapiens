// SPDX-License-Identifier: AGPL-3.0-only
enum CamerasAndSoundInputs {
    static let firstMacOSTheReadingsWereSeenWorkingOn = 26

    struct Reading {
        let soundInputs: [SoundInput]?
        let cameras: [Camera]?

        static let ofADeviceListThatCannotBeRead = Reading(soundInputs: nil, cameras: nil)

        var canReadSoundInputs: Bool { soundInputs != nil }
        var canReadCameras: Bool { cameras != nil }
    }

    static func wereSeenWorking(onMacOS majorVersion: Int) -> Bool {
        majorVersion >= firstMacOSTheReadingsWereSeenWorkingOn
    }
}
