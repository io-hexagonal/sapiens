// SPDX-License-Identifier: AGPL-3.0-only
enum CameraAndMicrophoneDevices {
    static let firstMacOSTheReadingsWereSeenWorkingOn = 26

    struct Reading {
        let microphoneDevices: [MicrophoneDevice]?
        let cameras: [Camera]?

        static let ofADeviceListThatCannotBeRead = Reading(microphoneDevices: nil, cameras: nil)

        var canReadMicrophoneDevices: Bool { microphoneDevices != nil }
        var canReadCameras: Bool { cameras != nil }
    }

    static func wereSeenWorking(onMacOS majorVersion: Int) -> Bool {
        majorVersion >= firstMacOSTheReadingsWereSeenWorkingOn
    }
}
