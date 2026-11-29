// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct SessionStartQuestion: Equatable, Identifiable {
    static let startingWithoutTheNetworkObserverIsPossible = "You can also start the session without the network observer."
    private static let withoutTheNetworkObserver = "Start without the network observer?"
    private static let whatTheReportWillSay = "The report will say that network connections were not covered."
    private static let theNetworkObserverIsNotOn = "The network observer is not on, so the report will say that network connections were not covered."

    let title: String
    let body: String
    let start: String
    let keep = "Not now"

    var id: String { "\(title) \(body)" }

    static func before(_ wording: SessionStartWording, networkObserver: NetworkObserverState) -> SessionStartQuestion? {
        let isWithoutTheNetworkObserver = isWithoutTheNetworkObserver(at: wording.invitation.level, networkObserver)
        switch (wording.asksBeforeStarting, isWithoutTheNetworkObserver) {
        case (false, false):
            return nil
        case (false, true):
            return SessionStartQuestion(title: withoutTheNetworkObserver, body: whatTheReportWillSay, start: "Start without it")
        case (true, false):
            return SessionStartQuestion(title: wording.questionBeforeStartingEarly, body: wording.whatToWeighBeforeStarting,
                                        start: "Start now anyway")
        case (true, true):
            return SessionStartQuestion(title: wording.questionBeforeStartingEarly,
                                        body: "\(wording.whatToWeighBeforeStarting) \(theNetworkObserverIsNotOn)", start: "Start now anyway")
        }
    }

    static func isWithoutTheNetworkObserver(at level: ObservationLevel, _ networkObserver: NetworkObserverState) -> Bool {
        level == .full && networkObserver.waitsForTheCandidate
    }
}
