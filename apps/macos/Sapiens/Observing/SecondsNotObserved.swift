// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct SecondsNotObserved {
    private static let secondsBetweenObservations: TimeInterval = 1

    private var secondsOnTheClockAtTheLastSecondObserved: TimeInterval?
    private var secondsBehindOneASecond: TimeInterval = 0

    mutating func aSecondWasObserved(atSecondsOnTheClock secondsOnTheClock: TimeInterval) {
        secondsBehindOneASecond = behind(atSecondsOnTheClock: secondsOnTheClock)
        secondsBehindOneASecond -= secondsBehindOneASecond.rounded(.down)
        secondsOnTheClockAtTheLastSecondObserved = secondsOnTheClock
    }

    func before(aSecondObservedAtSecondsOnTheClock secondsOnTheClock: TimeInterval) -> UInt32 {
        UInt32(min(behind(atSecondsOnTheClock: secondsOnTheClock).rounded(.down), TimeInterval(UInt32.max)))
    }

    private func behind(atSecondsOnTheClock secondsOnTheClock: TimeInterval) -> TimeInterval {
        guard let secondsOnTheClockAtTheLastSecondObserved else { return 0 }
        let sinceTheLastSecondObserved = secondsOnTheClock - secondsOnTheClockAtTheLastSecondObserved
        return max(0, secondsBehindOneASecond + sinceTheLastSecondObserved - Self.secondsBetweenObservations)
    }
}
