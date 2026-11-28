// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum MenuBarGlyphState: Equatable {
    case noSession, sessionRunning, needsYou

    init(live: LiveEvidence, isSessionRunning: Bool) {
        guard isSessionRunning else {
            self = .noSession
            return
        }
        self = live.notCoveredSinceTheFirstSecond.isEmpty ? .sessionRunning : .needsYou
    }
}
