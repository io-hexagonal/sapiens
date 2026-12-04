// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct SessionStartQuestion: Equatable, Identifiable {
    private static let withoutTheNetworkObserver = "Start without the network observer?"
    private static let whatTheReportWillSay = "The report will say that network connections were not covered."
    private static let theNetworkObserverIsNotOn = "The network observer is not on, so the report will say that network connections were not covered."

    let title: String
    let body: String
    let start: String
    let keep = "Not now"

    var id: String { "\(title) \(body)" }

    init(title: String, body: String, start: String) {
        self.title = title
        self.body = body
        self.start = start
    }

    init(asking reason: ReasonToAskBeforeStarting, in wording: SessionStartWording) {
        switch reason {
        case .theNetworkObserverIsNotOn:
            self.init(title: Self.withoutTheNetworkObserver, body: Self.whatTheReportWillSay, start: "Start without it")
        case .theInterviewIsFarAhead:
            self.init(title: wording.questionBeforeStartingEarly, body: wording.whatToWeighBeforeStarting, start: "Start now anyway")
        case .theInterviewIsFarAheadAndTheNetworkObserverIsNotOn:
            self.init(title: wording.questionBeforeStartingEarly,
                      body: "\(wording.whatToWeighBeforeStarting) \(Self.theNetworkObserverIsNotOn)", start: "Start now anyway")
        }
    }
}
