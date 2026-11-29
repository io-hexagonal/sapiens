// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct RehearsalScreen: View {
    private static let secondsInAMinute: TimeInterval = 60

    let startedAt: Date
    let coverage: LiveCoverage

    @Environment(SessionEngine.self) private var engine

    var body: some View {
        ScreenFrame(width: Width.invitationFlow, depth: .glass, title: "Rehearsal. Nothing is being sent.",
                    actions: ActionBar(primary: ScreenAction("End rehearsal", shortcut: .none, perform: engine.endSession))) {
            ScreenHeading(display: "Checking Sapiens on this Mac",
                          sub: "Before the interview, this shows that a session starts and observes here, and what it would not cover.")
            TimelineView(.periodic(from: startedAt, by: Self.secondsInAMinute)) { context in
                let rows = RehearsalChecklist.rows(startedAt: startedAt, now: context.date, coverage: coverage)
                VStack(spacing: 0) {
                    ForEach(Array(rows.enumerated()), id: \.element.id) { position, row in
                        if position > 0 { Hairline() }
                        ChecklistRow(mark: row.mark, subject: row.subject, reason: row.reason, state: .said(row.state))
                    }
                }
            }
        }
    }
}

#if DEBUG
#Preview {
    RehearsalScreen(startedAt: PreviewFixtures.startedAt, coverage: PreviewFixtures.coverageAtTheDeskWithNoInvitation)
        .withThePreviewsObjects()
}
#endif
