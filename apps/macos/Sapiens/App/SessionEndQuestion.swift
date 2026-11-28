// SPDX-License-Identifier: AGPL-3.0-only
import Foundation
import Observation

@Observable
final class SessionEndQuestion {
    enum Occasion: Identifiable {
        case endingNow, quitting
        var id: Self { self }
    }

    private(set) var occasion: Occasion?

    @ObservationIgnored private let engine: SessionEngine
    @ObservationIgnored private var replyToQuitting: ((_ quits: Bool) -> Void)?

    init(engine: SessionEngine) {
        self.engine = engine
    }

    func askToEndNow() {
        guard engine.isSessionRunning, occasion == nil else { return }
        occasion = .endingNow
    }

    func askToQuit(reply: @escaping (_ quits: Bool) -> Void) {
        replyToQuitting?(false)
        occasion = .quitting
        replyToQuitting = reply
    }

    func endTheSession() {
        let reply = putAwayTheQuestion()
        engine.endSession()
        reply?(true)
    }

    func keepTheSession() {
        withdrawTheQuestion()
    }

    func withdrawTheQuestion() {
        putAwayTheQuestion()?(false)
    }

    private func putAwayTheQuestion() -> ((_ quits: Bool) -> Void)? {
        let reply = replyToQuitting
        occasion = nil
        replyToQuitting = nil
        return reply
    }
}
