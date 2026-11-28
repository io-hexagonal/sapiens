// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct SessionScreen: View {
    let invitation: Invitation
    let startedAt: Date
    let endsAt: Date
    let hasALinkSetAside: Bool
    let live: LiveEvidence

    @State private var isConfirmingTheEnd = false

    var body: some View {
        ScreenFrame(width: Width.invitationFlow, depth: .deep,
                    actions: ActionBar(text: ScreenAction("End session…") { isConfirmingTheEnd = true })) {
            StatusLabel(kind: .live, words: "Session running")
                .padding(.bottom, Spacing.betweenRows)
            ScreenHeading(display: "What Sapiens sees now")
            PreviousWindowLine(whatIsDoneThere: "The evidence is still shown in the previous window.")
            if hasALinkSetAside {
                Text(verbatim: LinkSetAsideWording.duringTheSession)
                    .textStyle(.small)
                    .padding(.top, Spacing.betweenRows)
            }
        }
        .sheet(isPresented: $isConfirmingTheEnd) {
            EndSessionConfirmation()
        }
    }
}

#if DEBUG
#Preview {
    SessionScreen(invitation: PreviewFixtures.invitation(), startedAt: PreviewFixtures.startedAt, endsAt: PreviewFixtures.endsAt,
                  hasALinkSetAside: false, live: PreviewFixtures.live)
        .withThePreviewsObjects()
}
#endif
