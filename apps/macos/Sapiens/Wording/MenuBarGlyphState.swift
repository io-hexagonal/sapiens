// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum MenuBarGlyphState: Equatable {
    case noSession, sessionRunning, needsYou

    init(coverage: LiveCoverage, isSessionRunning: Bool) {
        guard isSessionRunning else {
            self = .noSession
            return
        }
        self = coverage.notCoveredSinceTheFirstSecond.isEmpty ? .sessionRunning : .needsYou
    }
}
