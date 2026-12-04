// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct ReportNotSavedConfirmation: View {
    let wording: ReportNotSavedWording
    let saveItElsewhere: () -> Void
    let quitWithoutTheReport: () -> Void
    let keepSapiensOpen: () -> Void

    var body: some View {
        ScreenFrame(width: Width.standingAlone, depth: .glass,
                    actions: ActionBar(text: ScreenAction(wording.quit, shortcut: .none, perform: quitWithoutTheReport),
                                       quiet: ScreenAction(wording.keep, shortcut: .cancel, perform: keepSapiensOpen),
                                       primary: ScreenAction(ReportNotSavedWording.saveItElsewhere, perform: saveItElsewhere))) {
            Text(verbatim: wording.question)
                .textStyle(.title)
                .accessibilityAddTraits(.isHeader)
                .padding(.bottom, Spacing.betweenRows)
            Text(verbatim: wording.whatIsLost)
                .textStyle(.body)
                .fixedSize(horizontal: false, vertical: true)
        }
        .onExitCommand(perform: keepSapiensOpen)
    }
}

#if DEBUG
#Preview {
    ReportNotSavedConfirmation(wording: ReportNotSavedWording(invitation: PreviewFixtures.invitation()), saveItElsewhere: {},
                               quitWithoutTheReport: {}, keepSapiensOpen: {})
        .withThePreviewsObjects()
}
#endif
