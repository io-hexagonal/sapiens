// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct ReadinessFacts: Equatable {
    var canReadKeyboardFocus = false
    var hasAskedForAccessibility = false
    var canReadWhetherWindowsHideFromCapture = false
    var hasAskedForScreenRecording = false
    var networkObserver = NetworkObserverState.checking
    var hasSeenTheNetworkObserverAtWork = false
    var isInTheApplicationsFolder = true
    var isInAReadOnlyPlace = false
    var notCoveredByTheMachine: [BlindSpot] = []
    var isVirtualMachine = false

    var isWhereMacOSRunsItsExtensions: Bool {
        isInTheApplicationsFolder && !isInAReadOnlyPlace
    }
}
