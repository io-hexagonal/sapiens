// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct RehearsalScreen: View {
    let invitation: Invitation?
    let startedAt: Date
    let live: LiveEvidence

    @Environment(SessionEngine.self) private var engine

    var body: some View {
        ScreenFrame(width: Width.invitationFlow, depth: .deep, title: "Rehearsal. Nothing is being sent.",
                    actions: ActionBar(primary: ScreenAction("End rehearsal", perform: engine.endSession))) {
            ScreenHeading(display: "This is what would be reported")
            PreviousWindowLine(whatIsDoneThere: "The evidence is still shown in the previous window.")
        }
    }
}

#if DEBUG
#Preview {
    RehearsalScreen(invitation: PreviewFixtures.invitation(), startedAt: PreviewFixtures.startedAt, live: PreviewFixtures.live)
        .withThePreviewsObjects()
}
#endif
