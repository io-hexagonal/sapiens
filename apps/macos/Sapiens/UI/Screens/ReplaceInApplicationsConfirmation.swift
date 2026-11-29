// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct ReplaceInApplicationsConfirmation: View {
    let whatIsReplaced: String
    let replace: () -> Void
    let keep: () -> Void

    var body: some View {
        ScreenFrame(width: Width.standingAlone, depth: .glass,
                    actions: ActionBar(quiet: ScreenAction(MoveToApplicationsWording.replace, shortcut: .none, perform: replace),
                                       primary: ScreenAction(MoveToApplicationsWording.keep, perform: keep))) {
            Text(verbatim: MoveToApplicationsWording.replacementQuestion)
                .textStyle(.title)
                .accessibilityAddTraits(.isHeader)
                .padding(.bottom, Spacing.betweenRows)
            Text(verbatim: whatIsReplaced)
                .textStyle(.body)
                .fixedSize(horizontal: false, vertical: true)
        }
        .onExitCommand(perform: keep)
    }
}

#if DEBUG
#Preview {
    ReplaceInApplicationsConfirmation(whatIsReplaced: "Applications already has Sapiens 0.1 (4). This copy, 0.1 (5), will take its place.",
                                      replace: {}, keep: {})
        .withThePreviewsObjects()
}
#endif
