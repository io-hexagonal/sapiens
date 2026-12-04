// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

extension MachineEnvironment {
    static func withNothingOutOfView(displayCount: UInt32 = 1) -> MachineEnvironment {
        MachineEnvironment(canReadKeyboardFocus: true, canCountInput: true, canReadWhetherWindowsHideFromCapture: true, canReadSoundInputs: true,
                           canReadCameras: true, displayCount: displayCount,
                           isMirrored: false, isVirtualMachine: false)
    }
}
