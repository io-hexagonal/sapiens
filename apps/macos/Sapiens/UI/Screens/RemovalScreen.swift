// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct RemovalScreen: View {
    private static let suggestedNameOfTheCopy = "Sapiens reports"

    let progress: Removal.Progress

    @Environment(Removal.self) private var removal
    @Environment(AppActions.self) private var actions
    @Environment(\.dismiss) private var dismiss

    private var hasRemoved: Bool { !progress.whatStayed.isEmpty }

    var body: some View {
        ScreenFrame(width: Width.standingAlone, depth: .glass, actions: actionBar) {
            ScreenHeading(display: hasRemoved ? "Not everything could be removed" : "Remove Sapiens from this Mac")
            let rows = RemovalChecklist.rows(of: progress)
            VStack(spacing: 0) {
                ForEach(Array(rows.enumerated()), id: \.element.id) { index, row in
                    if index > 0 { Hairline() }
                    ChecklistRow(mark: row.mark, subject: row.subject, reason: row.reason, state: state(of: row))
                }
            }
            let details = RemovalChecklist.details(of: progress)
            if !details.isEmpty {
                DetailsDisclosure(details: details)
                    .padding(.top, Spacing.unit)
            }
        }
        .disabled(progress.isUnderway)
    }

    private var actionBar: ActionBar {
        if progress.canBeTriedAgain {
            return ActionBar(text: ScreenAction("Back", shortcut: .cancel) { dismiss() },
                             primary: ScreenAction(RemovalChecklist.tryAgain, shortcut: .none, perform: removal.removeEverything))
        }
        if hasRemoved { return ActionBar(primary: ScreenAction(AppMenuWording.quit, perform: actions.quit)) }
        return ActionBar(text: ScreenAction("Back", shortcut: .cancel) { dismiss() },
                         primary: ScreenAction("Remove Sapiens", shortcut: .none, perform: removal.removeEverything))
    }

    private func state(of row: RemovalChecklist.Row) -> ChecklistRow.State {
        switch row.state {
        case .said(let words): .said(words)
        case .action(let title, .keepACopy): .action(title, perform: keepACopy)
        case .action(let title, .showAppInFinder): .action(title, perform: actions.showAppInFinder)
        }
    }

    private func keepACopy() {
        guard let folder = actions.askWhereToSaveAFolder(suggestedName: Self.suggestedNameOfTheCopy) else { return }
        removal.keepACopy(to: folder)
    }
}

#if DEBUG
#Preview {
    RemovalScreen(progress: Removal.Progress(hasReports: true, hasTheNetworkObserver: true))
        .withThePreviewsObjects()
}
#endif
