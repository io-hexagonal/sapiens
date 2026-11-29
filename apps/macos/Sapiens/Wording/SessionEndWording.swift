// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct SessionEndWording: Equatable {
    static let ask = "End session…"
    static let endTheRehearsal = "End rehearsal"

    let question: String
    let end: String
    let keep = "Keep the session"

    init(occasion: SessionEndQuestion.Occasion) {
        switch occasion {
        case .endingNow:
            question = "End the session now?"
            end = "End session"
        case .quitting:
            question = "Quitting ends the session"
            end = "End session and quit"
        }
    }
}
