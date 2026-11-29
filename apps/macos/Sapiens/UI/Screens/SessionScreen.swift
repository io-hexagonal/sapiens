// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct SessionScreen: View {
    let invitation: Invitation
    let startedAt: Date
    let endsAt: Date
    let hasALinkSetAside: Bool
    let coverage: LiveCoverage

    @Environment(SessionEndQuestion.self) private var question

    private var wording: SessionWording { SessionWording(invitation: invitation, endsAt: endsAt) }

    var body: some View {
        ScreenFrame(width: Width.invitationFlow, depth: .glass,
                    actions: ActionBar(text: ScreenAction("End session…", perform: question.askToEndNow))) {
            HStack(spacing: Spacing.betweenRows) {
                StatusLabel(kind: .live, words: "Session running")
                Text(verbatim: wording.forWhom)
                    .textStyle(.small)
            }
            .padding(.bottom, Spacing.betweenRows)
            ScreenHeading(display: wording.whenItEnds(),
                          sub: "You can close this window. The session goes on until then, or until you end it.")
            if !coverage.notCovered.isEmpty {
                NotCoveredList(heading: "Not covered right now", blindSpots: coverage.notCovered,
                               note: "If you can, change it. The report says what was not covered, and for how long.")
            }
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
                  hasALinkSetAside: false, coverage: PreviewFixtures.coverageWhenASecondDisplayIsPluggedIn)
        .withThePreviewsObjects()
}
#endif
