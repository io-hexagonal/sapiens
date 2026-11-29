// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct EndSessionConfirmation: View {
    let occasion: SessionEndQuestion.Occasion
    let endTheSession: () -> Void
    let keepTheSession: () -> Void

    private var wording: SessionEndWording { SessionEndWording(occasion: occasion) }

    var body: some View {
        ScreenFrame(width: Width.standingAlone, depth: .glass,
                    actions: ActionBar(quiet: ScreenAction(wording.end, shortcut: .none, perform: endTheSession),
                                       primary: ScreenAction(wording.keep, perform: keepTheSession))) {
            Text(verbatim: wording.question)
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
}

#if DEBUG
#Preview {
    EndSessionConfirmation(occasion: .quitting, endTheSession: {}, keepTheSession: {})
        .withThePreviewsObjects()
}
#endif
