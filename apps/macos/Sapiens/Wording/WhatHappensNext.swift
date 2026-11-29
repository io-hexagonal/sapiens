// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct WhatHappensNext {
    struct Step: Equatable, Identifiable {
        let title: String
        let detail: String

        var id: String { title }
    }

    static let heading = "What happens next"
    static let whatIsObservedInBrief =
        "Sapiens observes which apps are running and how they behave. It never reads your screen, or what you type or say."

    private static let whatMacOSAsksAtEveryLevel =
        "macOS asks you to allow Accessibility and Screen & System Audio Recording for Sapiens."
    private static let whatMacOSAsksOnlyAtTheFullLevel = "Then the network observer, with your password."
    private static let whereTheReasonsAre = "The next screen says why for each."

    let invitation: Invitation
    let now: Date
    var locale = Locale.current

    var steps: [Step] {
        [
            Step(title: "Get ready", detail: whatGettingReadyAsks),
            Step(title: "Rehearse if you like", detail: "A rehearsal runs the same way and is sent to nobody."),
            Step(title: "Start when the interview does", detail: whenItStartsAndHowLongItRuns),
        ]
    }

    private var whatGettingReadyAsks: String {
        switch invitation.level {
        case .standard: "\(Self.whatMacOSAsksAtEveryLevel) \(Self.whereTheReasonsAre)"
        case .full: "\(Self.whatMacOSAsksAtEveryLevel) \(Self.whatMacOSAsksOnlyAtTheFullLevel) \(Self.whereTheReasonsAre)"
        }
    }

    private var whenItStartsAndHowLongItRuns: String {
        let length = "The session can run for \(invitation.minutes) minutes, and you can end it at any time."
        let start = SessionStartWording(invitation: invitation, now: now, locale: locale).howFarAwayTheInterviewIs
        return [start.map { "\($0)." }, length].compactMap { $0 }.joined(separator: " ")
    }
}
