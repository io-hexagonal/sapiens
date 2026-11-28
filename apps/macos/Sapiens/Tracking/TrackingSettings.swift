// SPDX-License-Identifier: AGPL-3.0-only
import Foundation
import Observation

/// User-adjustable tracking options, kept in UserDefaults.
/// In a real product these would come from the organisation's policy.
@Observable
final class TrackingSettings {
    /// Seconds between screenshots.
    var screenshotInterval: TimeInterval { didSet { defaults.set(screenshotInterval, forKey: "screenshotInterval") } }
    /// Also take a screenshot when the app or window changes and after a burst of typing.
    var eventScreenshots: Bool { didSet { defaults.set(eventScreenshots, forKey: "eventScreenshots") } }
    /// Seconds without input before time counts as idle.
    var idleThreshold: TimeInterval { didSet { defaults.set(idleThreshold, forKey: "idleThreshold") } }
    /// Continuous screen recording. Off unless switched on.
    var recordingEnabled: Bool { didSet { defaults.set(recordingEnabled, forKey: "recordingEnabled") } }

    @ObservationIgnored private let defaults = UserDefaults.standard

    init() {
        let defaults = UserDefaults.standard
        defaults.register(defaults: ["screenshotInterval": 300.0, "idleThreshold": 120.0, "recordingEnabled": false,
                                     "eventScreenshots": true])
        screenshotInterval = defaults.double(forKey: "screenshotInterval")
        eventScreenshots = defaults.bool(forKey: "eventScreenshots")
        idleThreshold = defaults.double(forKey: "idleThreshold")
        recordingEnabled = defaults.bool(forKey: "recordingEnabled")
    }
}
