// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct DecliningSheet: View {
    let invitation: Invitation

    @Environment(SessionEngine.self) private var engine
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        ScreenFrame(width: Width.standingAlone, depth: .glass,
                    actions: ActionBar(text: ScreenAction("Back", shortcut: .cancel) { dismiss() },
                                       primary: ScreenAction("Close") {
                                           dismiss()
                                           engine.decline()
                                       })) {
            Text("You do not have to use Sapiens")
                .textStyle(.title)
                .accessibilityAddTraits(.isHeader)
                .padding(.bottom, Spacing.betweenRows)
            Text(verbatim: DeclineWording.advice(for: invitation))
                .textStyle(.body)
                .fixedSize(horizontal: false, vertical: true)
        }
    }
}

#if DEBUG
#Preview {
    DecliningSheet(invitation: PreviewFixtures.invitation())
        .withThePreviewsObjects()
}
#endif
