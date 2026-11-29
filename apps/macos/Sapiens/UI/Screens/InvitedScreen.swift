// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct InvitedScreen: View {
    let invitation: Invitation

    @Environment(SessionEngine.self) private var engine
    @Environment(AppActions.self) private var actions
    @State private var isDeclining = false

    private var wording: InvitationWording { InvitationWording(invitation: invitation) }

    var body: some View {
        ScreenFrame(width: Width.invitationFlow, depth: .glass,
                    actions: ActionBar(text: ScreenAction("I would rather not use this") { isDeclining = true },
                                       quiet: ScreenAction("Read how it works") { actions.open(.howItWorks) },
                                       primary: ScreenAction("Agree and get ready", perform: engine.agree))) {
            AskerLine(logo: invitation.logoImageData, words: wording.askerLine)
                .padding(.bottom, Spacing.betweenRows)
            ScreenHeading(display: "You have been invited to a session", sub: wording.titleAndSchedule())
            ObservationColumns(observed: .init(heading: "What Sapiens observes", items: wording.whatIsObserved),
                               neverRead: .init(heading: "What it never reads", items: InvitationWording.whatIsNeverRead))
                .padding(.bottom, Spacing.underTheSub)
            StatementPanel(leadIn: wording.policyLeadIn, statement: wording.policySentence.followed(by: wording.howTheReportTravels))
        }
        .sheet(isPresented: $isDeclining) {
            DecliningSheet(invitation: invitation)
        }
    }
}

#if DEBUG
#Preview {
    InvitedScreen(invitation: PreviewFixtures.invitation(level: .full))
        .withThePreviewsObjects()
}
#endif
