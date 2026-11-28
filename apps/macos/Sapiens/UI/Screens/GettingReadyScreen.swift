// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct GettingReadyScreen: View {
    let invitation: Invitation
    let failure: SessionEngine.Failure?
    let readiness: ReadinessFacts

    @Environment(SessionEngine.self) private var engine

    var body: some View {
        ScreenFrame(width: Width.invitationFlow, depth: .glass,
                    actions: ActionBar(text: ScreenAction("Back", perform: engine.backToInvitation),
                                       quiet: ScreenAction("Rehearse alone", perform: engine.beginRehearsal),
                                       primary: ScreenAction("Start session", perform: engine.beginSession))) {
            AskerLine(logo: invitation.logoImageData, words: InvitationWording(invitation: invitation).whoIsAsking)
                .padding(.bottom, Spacing.betweenRows)
            ScreenHeading(display: "Getting ready", sub: "About two minutes. You can stop and come back.")
            PreviousWindowLine(whatIsDoneThere: "Permissions are still set up in the previous window.")
            if let failure, let wording = FailureWording.panel(for: failure, under: invitation) {
                FailurePanel(wording: wording, reason: failure.reason, dismiss: engine.dismissFailure)
                    .padding(.top, Spacing.betweenRows)
            }
        }
    }
}

#if DEBUG
#Preview {
    GettingReadyScreen(invitation: PreviewFixtures.invitation(), failure: nil, readiness: PreviewFixtures.readiness)
        .withThePreviewsObjects()
}
#endif
