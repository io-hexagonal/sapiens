// SPDX-License-Identifier: AGPL-3.0-only
import Foundation
import Observation

@Observable
final class SessionEndAsking {
    enum Occasion: Identifiable {
        case endingNow, quitting
        var id: Self { self }
    }

    private(set) var occasion: Occasion?

    @ObservationIgnored private let engine: SessionEngine
    @ObservationIgnored private var replyToQuitting = PendingQuitReply()

    init(engine: SessionEngine) {
        self.engine = engine
    }

    func askToEndNow() {
        guard engine.isSessionRunning, occasion == nil else { return }
        occasion = .endingNow
    }

    func askToQuit(reply: @escaping (_ isTheSessionEnded: Bool) -> Void) {
        replyToQuitting.replace(with: reply)
        occasion = .quitting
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

    private func putAwayTheQuestion() -> ((_ isTheSessionEnded: Bool) -> Void)? {
        occasion = nil
        return replyToQuitting.take()
    }
}
