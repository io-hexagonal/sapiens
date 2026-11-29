// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct MoveToApplicationsWording: Equatable {
    enum Offer: Equatable {
        case move, showInFinder, quit
    }

    enum State: Equatable {
        case said(String)
        case offer(String, Offer)
    }

    static let move = "Move to Applications"
    static let whyItMoves = "macOS runs the network observer only for an app in the Applications folder."
    static let fromAReadOnlyPlace = "Sapiens is running from a disk image or a read-only copy. Once it is moved, use the copy in Applications from now on."
    static let whatToDoInstead = "In Finder, drag Sapiens into the Applications folder."
    static let notPermitted = "macOS did not let Sapiens copy itself into Applications. \(whatToDoInstead)"
    static let notCopied = "Sapiens could not be copied into Applications. \(whatToDoInstead)"
    static let movedButNotReopened = "Sapiens is now in Applications. Quit this copy, then open Sapiens from Applications."
    static let replacementQuestion = "Replace the Sapiens in Applications?"
    static let replace = "Replace it"
    static let keep = "Not now"

    let sentence: String
    let state: State
    let details: [String]

    init(progress: MoveToApplications.Progress, isInAReadOnlyPlace: Bool) {
        let why = isInAReadOnlyPlace ? "\(Self.whyItMoves) \(Self.fromAReadOnlyPlace)" : Self.whyItMoves
        switch progress {
        case .notStarted, .confirmingReplacement:
            self.init(sentence: why, state: .offer(Self.move, .move), details: [])
        case .moving:
            self.init(sentence: why, state: .said("Moving…"), details: [])
        case .failed(.notPermitted(let reason)):
            self.init(sentence: Self.notPermitted, state: .offer("Show in Finder", .showInFinder), details: [reason])
        case .failed(.notCopied(let reason)):
            self.init(sentence: Self.notCopied, state: .offer("Show in Finder", .showInFinder), details: [reason])
        case .movedButNotReopened:
            self.init(sentence: Self.movedButNotReopened, state: .offer(AppMenuWording.quit, .quit), details: [])
        }
    }

    private init(sentence: String, state: State, details: [String]) {
        self.sentence = sentence
        self.state = state
        self.details = details
    }

    static let everySentence = [whyItMoves, "\(whyItMoves) \(fromAReadOnlyPlace)", notPermitted, notCopied, movedButNotReopened]

    static func whatIsReplaced(in replacement: MoveToApplications.Replacement) -> String {
        guard let older = version(replacement.versionInApplications), let newer = version(replacement.versionOfThisCopy) else {
            return "Applications already has a copy of Sapiens. This copy will take its place."
        }
        return "Applications already has Sapiens \(older). This copy, \(newer), will take its place."
    }

    private static func version(_ version: MoveToApplications.Version) -> String? {
        switch (version.short, version.build) {
        case (let short?, let build?): "\(short) (\(build))"
        case (let short?, nil): short
        case (nil, _): nil
        }
    }
}
