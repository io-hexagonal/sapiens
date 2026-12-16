// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum RemovalChecklist {
    enum Action: Equatable {
        case keepACopy, showAppInFinder
    }

    enum State: Equatable {
        case said(String)
        case action(String, Action)
    }

    struct Row: Equatable, Identifiable {
        let mark: ChecklistMarkKind
        let subject: String
        let reason: String
        let state: State

        var id: String { subject }
    }

    private static let whyKeepACopy = "Keep a copy first if you have not sent the report."
    private static let whyTheCopyWasNotMade = "The copy could not be made. Try another place."
    private static let stillHere = State.said("Still here")
    static let tryAgain = "Try again"
    static let whatWaitsForTheNetworkObserver = "Your reports and Sapiens stay on this Mac until it is gone."
    static let whatWaitsForTheFolder = "Sapiens stays on this Mac until it is gone."

    static let whereTheNetworkObserverIsRemoved = "This copy cannot remove it. If you set it up, remove Sapiens from the copy in your Applications folder."

    private static let listsMacOSKeepsSapiensIn = [
        Row(mark: .toDo, subject: "Accessibility",
            reason: "macOS keeps Sapiens in this list. Remove it in \(SystemSettingsPath.accessibility).", state: .said("Yours to remove")),
        Row(mark: .toDo, subject: "Screen & System Audio Recording",
            reason: "macOS keeps Sapiens in this list. Remove it in \(SystemSettingsPath.screenRecording).", state: .said("Yours to remove")),
    ]

    static func rows(of progress: Removal.Progress) -> [Row] {
        progress.whatStayed.isEmpty ? rowsBeforeRemoving(progress) : progress.whatStayed.map(row(of:)) + listsMacOSKeepsSapiensIn
    }

    static func details(of progress: Removal.Progress) -> [String] {
        var details: [String] = []
        if case .notMade(let reason) = progress.copy { details.append(reason) }
        return details + progress.whatStayed.map(\.reason)
    }

    private static func rowsBeforeRemoving(_ progress: Removal.Progress) -> [Row] {
        var rows: [Row] = []
        if progress.hasReports { rows.append(yourReports(progress.copy)) }
        if progress.hasTheNetworkObserver {
            rows.append(Row(mark: .toDo, subject: "Network observer", reason: "macOS may ask for your password.",
                            state: .said("Will be removed")))
        }
        if progress.isTheNetworkObserverOutOfReach {
            rows.append(Row(mark: .toDo, subject: "Network observer", reason: whereTheNetworkObserverIsRemoved, state: .said("Stays")))
        }
        if progress.hasReports {
            rows.append(Row(mark: .toDo, subject: "Reports and rehearsals", reason: "With everything else Sapiens kept on this Mac.",
                            state: .said("Will be deleted")))
        }
        return rows + listsMacOSKeepsSapiensIn
    }

    private static func yourReports(_ copy: Removal.Copy) -> Row {
        switch copy {
        case .notKept:
            return Row(mark: .toDo, subject: "Your reports", reason: whyKeepACopy, state: .action("Keep a copy", .keepACopy))
        case .kept:
            return Row(mark: .done, subject: "Your reports", reason: whyKeepACopy, state: .said("Kept"))
        case .notMade:
            return Row(mark: .toDo, subject: "Your reports", reason: whyTheCopyWasNotMade, state: .action("Keep a copy", .keepACopy))
        }
    }

    private static func row(of leftover: Removal.Leftover) -> Row {
        switch leftover {
        case .networkObserver:
            Row(mark: .toDo, subject: "Network observer",
                reason: "Try again, or remove it in \(SystemSettingsPath.networkExtensions). \(whatWaitsForTheNetworkObserver)", state: stillHere)
        case .applicationSupportFolder:
            Row(mark: .toDo, subject: "Reports and rehearsals",
                reason: "Try again, or delete the Sapiens folder in your Library folder, under Application Support. \(whatWaitsForTheFolder)",
                state: stillHere)
        case .app:
            Row(mark: .toDo, subject: "Sapiens", reason: "Drag Sapiens to the Bin.", state: .action("Show in Finder", .showAppInFinder))
        }
    }
}
