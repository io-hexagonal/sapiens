// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum GettingReadyChecklist {
    enum Action: Equatable {
        case askForAccessibility, askForScreenRecording, showAppInFinder, setUpNetworkObserver, openNetworkExtensionSettings, allowFiltering
    }

    enum State: Equatable {
        case said(String)
        case action(String, Action)
    }

    struct Row: Equatable, Identifiable {
        let mark: ChecklistMarkKind
        let subject: String
        let reason: String
        var everyReasonItMayShow: [String] = []
        let state: State
        var details: [String] = []

        var id: String { subject }
    }

    private static let whyAccessibility = "So Sapiens can tell which app has keyboard focus. It does not read what is in the app."
    private static let whereToTurnOnAccessibility = "In \(SystemSettingsPath.accessibility), turn on Sapiens."
    private static let screenRecordingSubject = "Screen & System Audio Recording"
    private static let whyScreenRecording =
        "Only so macOS tells Sapiens truthfully which windows hide from screen sharing. Sapiens never captures the screen or reads what is on it."
    private static let whereToTurnOnScreenRecording = "In \(SystemSettingsPath.screenRecording), turn on Sapiens, then let macOS reopen it."
    private static let whyTheNetworkObserver = "So Sapiens can see which app contacts which service. It never looks inside a connection."
    private static let passwordWillBeAsked = "macOS will ask for your password."
    private static let whereToTurnOnTheNetworkObserver = "In \(SystemSettingsPath.networkExtensions), turn on Sapiens."
    private static let howToAllowFiltering = "macOS asks to let Sapiens filter network content. Choose Allow."
    private static let howToSeeItWorking = "Rehearse to see it working."
    private static let itWasSwitchedOff = "It was switched off in System Settings."
    private static let filteringWasNotAllowed = "Filtering was not allowed, so connections will not be observed."
    private static let restartFinishesIt = "macOS finishes setting it up when the Mac restarts."
    private static let itCannotBeSetUp = "It cannot be set up on this Mac, so which services apps contact will not be observed."
    private static let everythingAddedToWhyTheNetworkObserver = [
        passwordWillBeAsked, whereToTurnOnTheNetworkObserver, howToAllowFiltering, howToSeeItWorking, itWasSwitchedOff,
        filteringWasNotAllowed, restartFinishesIt, itCannotBeSetUp,
    ]

    private static let whereSapiensIs = Row(
        mark: .toDo, subject: "Where Sapiens is",
        reason: "macOS runs the network observer only for an app in the Applications folder. Move Sapiens there, then open it again.",
        state: .action("Show in Finder", .showAppInFinder))

    private static let notAVirtualMachine = Row(mark: .done, subject: "Not a virtual machine", reason: "Checked automatically.",
                                                state: .said("Fine"))

    static func rows(at level: ObservationLevel, from facts: ReadinessFacts) -> [Row] {
        var rows = [accessibility(facts), screenRecording(facts)]
        if level == .full { rows.append(networkObserver(facts.networkObserver)) }
        rows += facts.notCoveredByTheMachine.map {
            Row(mark: .notCovered, subject: $0.what, reason: $0.detail, state: .said("Will be noted"))
        }
        if !facts.isVirtualMachine { rows.append(notAVirtualMachine) }
        return rows
    }

    private static func accessibility(_ facts: ReadinessFacts) -> Row {
        let reasonOnceAsked = "\(whyAccessibility) \(whereToTurnOnAccessibility)"
        if facts.canReadKeyboardFocus {
            return Row(mark: .done, subject: "Accessibility", reason: whyAccessibility, state: .said("Granted"))
        }
        return Row(mark: .toDo, subject: "Accessibility", reason: facts.hasAskedForAccessibility ? reasonOnceAsked : whyAccessibility,
                   everyReasonItMayShow: [whyAccessibility, reasonOnceAsked], state: .action("Grant", .askForAccessibility))
    }

    private static func screenRecording(_ facts: ReadinessFacts) -> Row {
        let reasonOnceAsked = "\(whyScreenRecording) \(whereToTurnOnScreenRecording)"
        if facts.canReadWhetherWindowsHideFromCapture {
            return Row(mark: .done, subject: screenRecordingSubject, reason: whyScreenRecording, state: .said("Granted"))
        }
        return Row(mark: .toDo, subject: screenRecordingSubject, reason: facts.hasAskedForScreenRecording ? reasonOnceAsked : whyScreenRecording,
                   everyReasonItMayShow: [whyScreenRecording, reasonOnceAsked], state: .action("Grant", .askForScreenRecording))
    }

    private static func networkObserver(_ state: NetworkObserverState) -> Row {
        let everyReason = [whyTheNetworkObserver] + everythingAddedToWhyTheNetworkObserver.map { "\(whyTheNetworkObserver) \($0)" }
        func row(_ mark: ChecklistMarkKind, _ state: State, adding addition: String? = nil, details: [String] = []) -> Row {
            Row(mark: mark, subject: "Network observer", reason: [whyTheNetworkObserver, addition].compactMap { $0 }.joined(separator: " "),
                everyReasonItMayShow: everyReason, state: state, details: details)
        }
        switch state {
        case .checking: return row(.toDo, .said("Checking"))
        case .notSetUp: return row(.toDo, .action("Set up", .setUpNetworkObserver), adding: passwordWillBeAsked)
        case .awaitingApproval:
            return row(.toDo, .action("Open System Settings", .openNetworkExtensionSettings), adding: whereToTurnOnTheNetworkObserver)
        case .awaitingFilterConsent: return row(.toDo, .said("Allow it"), adding: howToAllowFiltering)
        case .on: return row(.done, .said("Ready"), adding: howToSeeItWorking)
        case .extensionSwitchedOff:
            return row(.toDo, .action("Open System Settings", .openNetworkExtensionSettings), adding: itWasSwitchedOff)
        case .filterSwitchedOff: return row(.toDo, .action("Turn on again", .allowFiltering), adding: itWasSwitchedOff)
        case .refused: return row(.toDo, .action("Set up", .setUpNetworkObserver), adding: filteringWasNotAllowed)
        case .awaitingRestart: return row(.toDo, .said("Restart to finish"), adding: restartFinishesIt)
        case .cannotBeSetUp(.notInApplications), .cannotBeSetUp(.inAReadOnlyPlace): return whereSapiensIs
        case .cannotBeSetUp(.notPermittedOnThisMac(let domain, let code)), .cannotBeSetUp(.unexpected(let domain, let code)):
            return row(.notCovered, .said("Will be noted"), adding: itCannotBeSetUp, details: ["\(domain) \(code)"])
        }
    }
}
