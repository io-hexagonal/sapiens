// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum DurationInWords {
    private static let secondsInAMinute = 60
    private static let secondsInAnHour = 3600

    static func of(seconds: Int) -> String {
        let (hours, minutes, remainingSeconds) = hoursMinutesAndSeconds(seconds)
        if hours > 0 { return String(format: "%dh %02dm", hours, minutes) }
        if minutes > 0 { return String(format: "%dm %02ds", minutes, remainingSeconds) }
        return "\(remainingSeconds)s"
    }

    static func offsetFromStart(seconds: Int) -> String {
        let (hours, minutes, remainingSeconds) = hoursMinutesAndSeconds(seconds)
        return hours > 0
            ? String(format: "%d:%02d:%02d", hours, minutes, remainingSeconds)
            : String(format: "%d:%02d", minutes, remainingSeconds)
    }

    private static func hoursMinutesAndSeconds(_ seconds: Int) -> (Int, Int, Int) {
        (seconds / secondsInAnHour, seconds % secondsInAnHour / secondsInAMinute, seconds % secondsInAMinute)
    }
}
