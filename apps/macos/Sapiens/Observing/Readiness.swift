// SPDX-License-Identifier: AGPL-3.0-only
import Foundation
import Observation

@Observable
final class Readiness {
    private(set) var facts: ReadinessFacts

    init() {
        facts = ReadinessFacts(isInTheApplicationsFolder: AppLocation.isInTheApplicationsFolder,
                               isTranslocated: AppLocation.isTranslocated)
    }

    func askForAccessibility() {}

    func openAccessibilitySettings() {}

    func setUpNetworkObserver() {}

    func openNetworkExtensionSettings() {}

    func removeNetworkObserver() {}

    func startWatching() {}

    func stopWatching() {}
}
