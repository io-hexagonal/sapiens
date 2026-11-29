// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum NetworkObserverSteps {
    private typealias Row = GettingReadyChecklist.Row
    private typealias Step = GettingReadyChecklist.Step
    private typealias State = GettingReadyChecklist.State

    static let subject = "Network observer"
    static let why = "So Sapiens can see which app contacts which service. It never looks inside a connection."
    static let everyStep = ["Move Sapiens to Applications", "Allow the extension in System Settings", "Allow filtering when macOS asks"]

    private static let theFilteringAlert = "“Sapiens” Would Like to Filter Network Content"
    private static let whatSettingUpLeadsTo = "macOS will ask you to allow it in System Settings, with your password."
    private static let waitingForApproval =
        "macOS is waiting for you to allow it. In \(SystemSettingsPath.networkExtensions), turn on Sapiens, then click Done. "
            + "macOS asks for your password."
    private static let extensionSwitchedOff =
        "It was switched off. In \(SystemSettingsPath.networkExtensions), turn on Sapiens, then click Done."
    private static let restartFinishesIt = "macOS finishes setting it up when the Mac restarts."
    private static let waitingForFilterConsent = "macOS is waiting for you to allow filtering. In its alert, \(theFilteringAlert), click Allow."
    private static let filteringWasNotAllowed = "Filtering was not allowed, so connections will not be observed. Ask again, then click Allow."
    private static let filterSwitchedOff = "Filtering was switched off in System Settings. Turn it on again, then click Allow if macOS asks."
    private static let waitingToSeeItWork = "Waiting to see a first connection, which shows that it works."
    private static let seenAtWork = "It has just seen a connection, so it is working."
    private static let itCannotBeSetUp = "It cannot be set up on this Mac, so which services apps contact will not be observed."
    private static let thisVersionCarriesNone =
        "This version of Sapiens does not observe connections, so which services apps contact will not be seen. The report says so."
    private static let whereOtherFiltersAreListed = "Content filters of other apps, such as VPN and security apps, are listed in System Settings › Network."

    static let everyGuidance = MoveToApplicationsWording.everySentence + [
        whatSettingUpLeadsTo, waitingForApproval, extensionSwitchedOff, restartFinishesIt, waitingForFilterConsent, filteringWasNotAllowed,
        filterSwitchedOff, waitingToSeeItWork, seenAtWork, itCannotBeSetUp, thisVersionCarriesNone,
    ]

    private static let checkAgain = GettingReadyChecklist.QuietAction(title: "Check again", action: .checkAgain)

    static func row(for state: NetworkObserverState, hasBeenSeenAtWork: Bool, isInAReadOnlyPlace: Bool,
                    moving: MoveToApplications.Progress) -> GettingReadyChecklist.Row {
        func row(_ state: State, mark: ChecklistMarkKind = .toDo, steps: [Step], _ guidance: String?, details: [String] = [],
                 checksAgain: Bool = false) -> Row {
            Row(mark: mark, subject: subject, reason: why, state: state, details: details, steps: steps, guidance: guidance,
                everyGuidanceItMayShow: everyGuidance, quietAction: checksAgain ? checkAgain : nil)
        }
        switch state {
        case .checking:
            return row(.said("Checking"), steps: steps(done: 1), nil)
        case .cannotBeSetUp(.notInApplications), .cannotBeSetUp(.inAReadOnlyPlace):
            let move = MoveToApplicationsWording(progress: moving, isInAReadOnlyPlace: isInAReadOnlyPlace)
            return row(self.state(of: move), steps: steps(done: 0, current: 0), move.sentence, details: move.details)
        case .notSetUp:
            return row(.action("Set up", .setUpNetworkObserver), steps: steps(done: 1, current: 1), whatSettingUpLeadsTo)
        case .awaitingApproval:
            return row(.action("Open System Settings", .openNetworkExtensionSettings), steps: steps(done: 1, current: 1), waitingForApproval,
                       checksAgain: true)
        case .extensionSwitchedOff:
            return row(.action("Open System Settings", .openNetworkExtensionSettings), steps: steps(done: 1, current: 1),
                       extensionSwitchedOff, checksAgain: true)
        case .awaitingRestart:
            return row(.said("Restart to finish"), steps: steps(done: 1, current: 1), restartFinishesIt)
        case .awaitingFilterConsent:
            return row(.said("Waiting for you"), steps: steps(done: 2, current: 2), waitingForFilterConsent, checksAgain: true)
        case .refused:
            return row(.action("Ask again", .allowFiltering), steps: steps(done: 2, current: 2), filteringWasNotAllowed)
        case .filterSwitchedOff:
            return row(.action("Turn on again", .allowFiltering), steps: steps(done: 2, current: 2), filterSwitchedOff, checksAgain: true)
        case .on:
            return row(.said("Ready"), mark: .done, steps: steps(done: everyStep.count), hasBeenSeenAtWork ? seenAtWork : waitingToSeeItWork)
        case .cannotBeSetUp(.notInThisBuild):
            return row(.said("Will be noted"), mark: .notCovered, steps: [], thisVersionCarriesNone)
        case .cannotBeSetUp(.notPermittedOnThisMac(let domain, let code)):
            return row(.said("Will be noted"), mark: .notCovered, steps: [], itCannotBeSetUp, details: ["\(domain) \(code)"])
        case .cannotBeSetUp(.unexpected(let domain, let code)):
            return row(.said("Will be noted"), mark: .notCovered, steps: [], itCannotBeSetUp, details: ["\(domain) \(code)", whereOtherFiltersAreListed])
        }
    }

    private static func steps(done: Int, current: Int? = nil) -> [Step] {
        everyStep.enumerated().map { position, words in
            Step(words: words, progress: position < done ? .done : position == current ? .current : .toCome)
        }
    }

    private static func state(of move: MoveToApplicationsWording) -> State {
        switch move.state {
        case .said(let words): .said(words)
        case .offer(let title, .move): .action(title, .moveToApplications)
        case .offer(let title, .showInFinder): .action(title, .showAppInFinder)
        case .offer(let title, .quit): .action(title, .quit)
        }
    }
}
