// SPDX-License-Identifier: AGPL-3.0-only
import Foundation
import Observation

@Observable
final class ReportNotSavedAsking {
    private(set) var isAsked = false

    @ObservationIgnored private let engine: SessionEngine
    @ObservationIgnored private var replyToQuitting = PendingQuitReply()

    init(engine: SessionEngine) {
        self.engine = engine
    }

    func askToQuit(reply: @escaping (_ quits: Bool) -> Void) {
        replyToQuitting.replace(with: reply)
        isAsked = true
    }

    func saveItElsewhere(askingWhereWith askWhere: (_ suggestedName: String, _ isSealed: Bool) -> URL?) {
        engine.saveTheReportElsewhere(askingWhereWith: askWhere)
        if !engine.holdsTheReportOfASessionThatIsNotSaved { putAwayTheQuestion()?(true) }
    }

    func quitWithoutTheReport() {
        putAwayTheQuestion()?(true)
    }

    func keepSapiensOpen() {
        putAwayTheQuestion()?(false)
    }

    private func putAwayTheQuestion() -> ((_ quits: Bool) -> Void)? {
        isAsked = false
        return replyToQuitting.take()
    }
}
