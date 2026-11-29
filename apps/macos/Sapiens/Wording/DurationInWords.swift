// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum DurationInWords {
    private static let secondsInAMinute = 60
    private static let secondsInAnHour = 3600

    static func of(seconds: Int) -> String {
        let hours = seconds / secondsInAnHour
        let minutes = seconds % secondsInAnHour / secondsInAMinute
        if hours > 0 { return String(format: "%dh %02dm", hours, minutes) }
        if minutes > 0 { return String(format: "%dm %02ds", minutes, seconds % secondsInAMinute) }
        return "\(seconds % secondsInAMinute)s"
    }
}
