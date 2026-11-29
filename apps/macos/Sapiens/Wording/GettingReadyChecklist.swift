// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum GettingReadyChecklist {
    enum Action: Equatable {
        case askForAccessibility, askForScreenRecording, moveToApplications, showAppInFinder, quit, setUpNetworkObserver,
             openNetworkExtensionSettings, allowFiltering, checkAgain
    }

    enum State: Equatable {
        case said(String)
        case action(String, Action)
    }

    struct Step: Equatable {
        enum Progress: Equatable {
            case done, current, toCome
        }

        let words: String
        let progress: Progress
    }

    struct QuietAction: Equatable {
        let title: String
        let action: Action
    }

    struct Row: Equatable, Identifiable {
        let mark: ChecklistMarkKind
        let subject: String
        let reason: String
        var everyReasonItMayShow: [String] = []
        let state: State
        var details: [String] = []
        var steps: [Step] = []
        var guidance: String?
        var everyGuidanceItMayShow: [String] = []
        var quietAction: QuietAction?

        var id: String { subject }
    }

    private static let whyAccessibility = "So Sapiens can tell which app has keyboard focus. It does not read what is in the app."
    private static let whereToTurnOnAccessibility = "In \(SystemSettingsPath.accessibility), turn on Sapiens."
    private static let screenRecordingSubject = "Screen & System Audio Recording"
    private static let whyScreenRecording =
        "Only so macOS tells Sapiens truthfully which windows hide from screen sharing. Sapiens never captures the screen or reads what is on it."
    private static let whereToTurnOnScreenRecording = "In \(SystemSettingsPath.screenRecording), turn on Sapiens, then let macOS reopen it."
    private static let notAVirtualMachine = Row(mark: .done, subject: "Not a virtual machine", reason: "Checked automatically.",
                                                state: .said("Fine"))

    static func rows(at level: ObservationLevel, from facts: ReadinessFacts, moving: MoveToApplications.Progress = .notStarted) -> [Row] {
        var rows = [accessibility(facts), screenRecording(facts)]
        if level == .full {
            rows.append(NetworkObserverSteps.row(for: facts.networkObserver, hasBeenSeenAtWork: facts.hasSeenTheNetworkObserverAtWork,
                                                 isInAReadOnlyPlace: facts.isInAReadOnlyPlace, moving: moving))
        }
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
}
