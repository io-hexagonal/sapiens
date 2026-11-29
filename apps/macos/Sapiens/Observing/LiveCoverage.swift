// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct LiveCoverage: Equatable {
    var notCovered: [BlindSpot] = []
    var notCoveredInTheFirstSecond: [BlindSpot]?

    var hasObservedItsFirstSecond: Bool {
        notCoveredInTheFirstSecond != nil
    }

    var notCoveredSinceTheFirstSecond: [BlindSpot] {
        let notCoveredFromTheStart = Set((notCoveredInTheFirstSecond ?? notCovered).map(\.what))
        return notCovered.filter { !notCoveredFromTheStart.contains($0.what) }
    }
}
