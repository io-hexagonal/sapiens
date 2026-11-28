// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum MenuBarGlyphState: Equatable {
    case noSession, sessionRunning, needsYou

    init(notCoveredInTheFirstSecond: [BlindSpot]?, notCoveredNow: [BlindSpot], isSessionRunning: Bool) {
        guard isSessionRunning else {
            self = .noSession
            return
        }
        let notCoveredFromTheStart = Set((notCoveredInTheFirstSecond ?? notCoveredNow).map(\.what))
        self = notCoveredNow.contains { !notCoveredFromTheStart.contains($0.what) } ? .needsYou : .sessionRunning
    }
}
