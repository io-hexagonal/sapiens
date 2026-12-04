// SPDX-License-Identifier: AGPL-3.0-only
import AppKit
import ApplicationServices

enum EnvironmentOfThisMac {
    private static let isVirtualMachine: Bool = {
        var value: Int32 = 0
        var size = MemoryLayout<Int32>.size
        return sysctlbyname("kern.hv_vmm_present", &value, &size, nil, 0) == 0 && value == 1
    }()

    static func read(devices: CamerasAndSoundInputs.WhatCanBeRead) -> MachineEnvironment {
        MachineEnvironment(canReadKeyboardFocus: AXIsProcessTrusted(),
                           canCountInput: true,
                           canReadWhetherWindowsHideFromCapture: CGPreflightScreenCaptureAccess(),
                           canReadSoundInputs: devices.canReadSoundInputs,
                           canReadCameras: devices.canReadCameras,
                           displayCount: UInt32(NSScreen.screens.count),
                           isMirrored: CGDisplayIsInMirrorSet(CGMainDisplayID()) != 0,
                           isVirtualMachine: isVirtualMachine)
    }
}
