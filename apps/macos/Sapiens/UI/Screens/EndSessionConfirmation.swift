// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct EndSessionConfirmation: View {
    let occasion: SessionEndQuestion.Occasion
    let endTheSession: () -> Void
    let keepTheSession: () -> Void

    var body: some View {
        ScreenFrame(width: Width.standingAlone, depth: .glass,
                    actions: ActionBar(quiet: ScreenAction(titleOfTheEnd, shortcut: .none, perform: endTheSession),
                                       primary: ScreenAction("Keep the session", perform: keepTheSession))) {
            Text(verbatim: question)
                .textStyle(.title)
                .accessibilityAddTraits(.isHeader)
                .padding(.bottom, Spacing.betweenRows)
            TimelineView(.everyMinute) { context in
                Text(verbatim: SessionWording.whatTheReportWillSay(endingAt: context.date))
                    .textStyle(.body)
                    .fixedSize(horizontal: false, vertical: true)
            }
        }
        .onExitCommand(perform: keepTheSession)
    }

    private var question: String {
        switch occasion {
        case .endingNow: "End the session now?"
        case .quitting: "Quitting ends the session"
        }
    }

    private var titleOfTheEnd: String {
        switch occasion {
        case .endingNow: "End session"
        case .quitting: "End session and quit"
        }
    }
}

#if DEBUG
#Preview {
    EndSessionConfirmation(occasion: .quitting, endTheSession: {}, keepTheSession: {})
        .withThePreviewsObjects()
}
#endif
