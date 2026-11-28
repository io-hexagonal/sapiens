// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum RemovalChecklist {
    enum Mark: Equatable {
        case done, toDo
    }

    enum Action: Equatable {
        case keepACopy, showAppInFinder
    }

    enum State: Equatable {
        case said(String)
        case action(String, Action)
    }

    struct Row: Equatable, Identifiable {
        let mark: Mark
        let subject: String
        let reason: String
        let state: State

        var id: String { subject }
    }

    private static let whyKeepACopy = "Keep a copy first if you have not sent the report."
    private static let whyTheCopyWasNotMade = "The copy could not be made. Try another place."
    private static let stillHere = State.said("Still here")

    private static let accessibility = Row(
        mark: .toDo, subject: "Accessibility",
        reason: "macOS keeps Sapiens in this list. Remove it in System Settings › Privacy & Security › Accessibility.",
        state: .said("Yours to remove"))

    static func rows(of progress: Removal.Progress) -> [Row] {
        progress.whatStayed.isEmpty ? rowsBeforeRemoving(progress) : progress.whatStayed.map(row(of:)) + [accessibility]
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
        if progress.hasReports {
            rows.append(Row(mark: .toDo, subject: "Reports and rehearsals", reason: "With everything else Sapiens kept on this Mac.",
                            state: .said("Will be deleted")))
        }
        return rows + [accessibility]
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
                reason: "Remove it in System Settings › General › Login Items & Extensions › Network Extensions.", state: stillHere)
        case .applicationFolder:
            Row(mark: .toDo, subject: "Reports and rehearsals",
                reason: "Delete the Sapiens folder in your Library folder, under Application Support.", state: stillHere)
        case .app:
            Row(mark: .toDo, subject: "Sapiens", reason: "Drag Sapiens to the Bin.", state: .action("Show in Finder", .showAppInFinder))
        }
    }
}
