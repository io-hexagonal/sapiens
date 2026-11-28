// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct LiveEvidence {
    var apps: [AppEvidence] = []
    var notCovered: [BlindSpot] = []
    var appsSeenInsideAnAppBundle: Set<String> = []
    var notCoveredInTheFirstSecond: [BlindSpot]?

    var notCoveredSinceTheFirstSecond: [BlindSpot] {
        let notCoveredFromTheStart = Set((notCoveredInTheFirstSecond ?? notCovered).map(\.what))
        return notCovered.filter { !notCoveredFromTheStart.contains($0.what) }
    }
}
