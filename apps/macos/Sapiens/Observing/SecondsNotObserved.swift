// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct SecondsNotObserved {
    private static let nanosecondsInASecond: UInt64 = 1_000_000_000
    private static let mostSecondsOnTheClockCounted: TimeInterval = 18_000_000_000

    private let nanosecondsOnTheClockWhenObservingBegan: UInt64
    private var nanosecondsTheScheduleBeganEarlier: UInt64 = 0
    private var secondsAccountedFor: UInt64 = 0

    init(sinceObservingBeganAtSecondsOnTheClock secondsOnTheClock: TimeInterval) {
        nanosecondsOnTheClockWhenObservingBegan = Self.nanoseconds(secondsOnTheClock)
    }

    mutating func beforeASecondObserved(atSecondsOnTheClock secondsOnTheClock: TimeInterval) -> UInt32 {
        let thisSecond = secondsAccountedFor.addingSaturating(1)
        let sinceObservingBegan = Self.nanoseconds(secondsOnTheClock).subtractingSaturating(nanosecondsOnTheClockWhenObservingBegan)
        var wholeSecondsOnTheSchedule = sinceObservingBegan.addingSaturating(nanosecondsTheScheduleBeganEarlier) / Self.nanosecondsInASecond
        if wholeSecondsOnTheSchedule < thisSecond {
            nanosecondsTheScheduleBeganEarlier = thisSecond.multipliedSaturating(by: Self.nanosecondsInASecond).subtractingSaturating(sinceObservingBegan)
            wholeSecondsOnTheSchedule = thisSecond
        }
        let stated = UInt32(min(wholeSecondsOnTheSchedule - thisSecond, UInt64(UInt32.max)))
        secondsAccountedFor = thisSecond.addingSaturating(UInt64(stated))
        return stated
    }

    mutating func theSecondWasNotShown(secondsNotObservedBeforeIt: UInt32) {
        secondsAccountedFor = secondsAccountedFor.subtractingSaturating(UInt64(secondsNotObservedBeforeIt).addingSaturating(1))
    }

    private static func nanoseconds(_ secondsOnTheClock: TimeInterval) -> UInt64 {
        UInt64((min(max(0, secondsOnTheClock), mostSecondsOnTheClockCounted) * TimeInterval(nanosecondsInASecond)).rounded())
    }
}

private extension UInt64 {
    func addingSaturating(_ other: UInt64) -> UInt64 {
        let (sum, overflows) = addingReportingOverflow(other)
        return overflows ? .max : sum
    }

    func subtractingSaturating(_ other: UInt64) -> UInt64 {
        self > other ? self - other : 0
    }

    func multipliedSaturating(by other: UInt64) -> UInt64 {
        let (product, overflows) = multipliedReportingOverflow(by: other)
        return overflows ? .max : product
    }
}
