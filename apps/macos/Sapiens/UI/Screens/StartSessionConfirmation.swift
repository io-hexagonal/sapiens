// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct StartSessionConfirmation: View {
    let invitation: Invitation

    @Environment(SessionEngine.self) private var engine
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        ScreenFrame(width: Width.standingAlone, depth: .glass,
                    actions: ActionBar(quiet: ScreenAction("Start session", shortcut: .none) {
                                           dismiss()
                                           engine.beginSession()
                                       },
                                       primary: ScreenAction("Not now") { dismiss() })) {
            Text("Start the session now?")
                .textStyle(.title)
                .accessibilityAddTraits(.isHeader)
                .padding(.bottom, Spacing.betweenRows)
            Text(verbatim: SessionStartWording(invitation: invitation, now: .now).whatToWeighBeforeStarting)
                .textStyle(.body)
                .fixedSize(horizontal: false, vertical: true)
        }
        .onExitCommand { dismiss() }
    }
}

#if DEBUG
#Preview {
    StartSessionConfirmation(invitation: PreviewFixtures.invitation())
        .withThePreviewsObjects()
}
#endif
