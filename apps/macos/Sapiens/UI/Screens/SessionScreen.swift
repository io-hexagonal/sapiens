// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct SessionScreen: View {
    let invitation: Invitation
    let startedAt: Date
    let endsAt: Date
    let hasALinkSetAside: Bool
    let live: LiveEvidence

    @Environment(SessionEndQuestion.self) private var question

    var body: some View {
        ScreenFrame(width: Width.invitationFlow, depth: .deep,
                    actions: ActionBar(text: ScreenAction("End session…", perform: question.askToEndNow))) {
            HStack(spacing: Spacing.betweenRows) {
                StatusLabel(kind: .live, words: "Session running")
                Text(verbatim: SessionWording(invitation: invitation, endsAt: endsAt).forWhomAndWhenItEnds())
                    .textStyle(.small)
            }
            .padding(.bottom, Spacing.betweenRows)
            ScreenHeading(display: "What Sapiens sees now")
            LiveEvidenceList(evidence: LiveEvidenceWording(live))
            if hasALinkSetAside {
                StatementPanel(statement: LinkSetAsideWording.duringTheSession)
                    .padding(.top, Spacing.insideAPanel)
            }
        }
        .sheet(item: occasionOfTheQuestion) { occasion in
            EndSessionConfirmation(occasion: occasion, endTheSession: question.endTheSession, keepTheSession: question.keepTheSession)
        }
        .onDisappear(perform: question.withdrawTheQuestion)
    }

    private var occasionOfTheQuestion: Binding<SessionEndQuestion.Occasion?> {
        Binding(get: { question.occasion }, set: { if $0 == nil { question.withdrawTheQuestion() } })
    }
}

#if DEBUG
#Preview {
    SessionScreen(invitation: PreviewFixtures.invitation(), startedAt: PreviewFixtures.startedAt, endsAt: PreviewFixtures.endsAt,
                  hasALinkSetAside: false, live: PreviewFixtures.liveWhenASecondDisplayIsPluggedIn)
        .withThePreviewsObjects()
}
#endif
