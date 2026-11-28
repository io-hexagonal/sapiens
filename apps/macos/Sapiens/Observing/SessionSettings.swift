// SPDX-License-Identifier: AGPL-3.0-only
import Foundation
import Observation

@Observable
final class SessionSettings {
    private static let nameOfTheIdleThresholdInDefaults = "idleThreshold"

    var secondsWithoutInputBeforeIdle: TimeInterval {
        didSet { defaults.set(secondsWithoutInputBeforeIdle, forKey: Self.nameOfTheIdleThresholdInDefaults) }
    }

    @ObservationIgnored private let defaults = UserDefaults.standard

    init() {
        let defaults = UserDefaults.standard
        defaults.register(defaults: [Self.nameOfTheIdleThresholdInDefaults: 120.0])
        secondsWithoutInputBeforeIdle = defaults.double(forKey: Self.nameOfTheIdleThresholdInDefaults)
    }
}
