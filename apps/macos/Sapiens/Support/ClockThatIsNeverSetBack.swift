// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum ClockThatIsNeverSetBack {
    private static let nanosecondsInASecond: TimeInterval = 1_000_000_000

    static func secondsCountedWhileTheMacSleepsToo() -> TimeInterval {
        TimeInterval(clock_gettime_nsec_np(CLOCK_MONOTONIC)) / nanosecondsInASecond
    }
}
