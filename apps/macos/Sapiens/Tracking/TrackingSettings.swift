// SPDX-License-Identifier: AGPL-3.0-only
import Foundation
import Observation

@Observable
final class TrackingSettings {
    var secondsBetweenScreenshots: TimeInterval { didSet { defaults.set(secondsBetweenScreenshots, forKey: "screenshotInterval") } }
    var eventScreenshots: Bool { didSet { defaults.set(eventScreenshots, forKey: "eventScreenshots") } }
    var secondsWithoutInputBeforeIdle: TimeInterval { didSet { defaults.set(secondsWithoutInputBeforeIdle, forKey: "idleThreshold") } }
    var recordingEnabled: Bool { didSet { defaults.set(recordingEnabled, forKey: "recordingEnabled") } }

    @ObservationIgnored private let defaults = UserDefaults.standard

    init() {
        let defaults = UserDefaults.standard
        defaults.register(defaults: ["screenshotInterval": 300.0, "idleThreshold": 120.0, "recordingEnabled": false,
                                     "eventScreenshots": true])
        secondsBetweenScreenshots = defaults.double(forKey: "screenshotInterval")
        eventScreenshots = defaults.bool(forKey: "eventScreenshots")
        secondsWithoutInputBeforeIdle = defaults.double(forKey: "idleThreshold")
        recordingEnabled = defaults.bool(forKey: "recordingEnabled")
    }
}
