// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct LiveCoverage: Equatable {
    private(set) var notCovered: [BlindSpot] = []
    private(set) var notCoveredInTheFirstSecond: [BlindSpot]?

    mutating func forgetTheFirstSecond() {
        notCoveredInTheFirstSecond = nil
    }

    mutating func record(notCoveredThisSecond: [BlindSpot]) {
        notCovered = notCoveredThisSecond
        if notCoveredInTheFirstSecond == nil { notCoveredInTheFirstSecond = notCoveredThisSecond }
    }

    mutating func forgetWhatIsNotCoveredNow() {
        notCovered = []
    }

    var hasObservedItsFirstSecond: Bool {
        notCoveredInTheFirstSecond != nil
    }

    var notCoveredSinceTheFirstSecond: [BlindSpot] {
        let notCoveredFromTheStart = Set((notCoveredInTheFirstSecond ?? notCovered).map(\.what))
        return notCovered.filter { !notCoveredFromTheStart.contains($0.what) }
    }
}
