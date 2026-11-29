// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct RehearsalScreen: View {
    private static let secondsInAMinute: TimeInterval = 60

    let invitation: Invitation?
    let startedAt: Date
    let live: LiveEvidence

    @Environment(SessionEngine.self) private var engine

    private var wording: RehearsalWording { RehearsalWording(invitation: invitation) }

    var body: some View {
        ScreenFrame(width: Width.invitationFlow, depth: .deep, title: "Rehearsal. Nothing is being sent.",
                    actions: ActionBar(primary: ScreenAction("End rehearsal", shortcut: .none, perform: engine.endSession))) {
            TimelineView(.periodic(from: startedAt, by: Self.secondsInAMinute)) { context in
                ScreenHeading(display: "This is what would be reported",
                              sub: RehearsalWording.howMuchIsSeen(from: startedAt, to: context.date))
            }
            LiveEvidenceList(evidence: LiveEvidenceWording(live))
            StatementPanel(leadIn: wording.policyLeadIn, statement: wording.policySentence)
                .padding(.top, Spacing.insideAPanel)
        }
    }
}

#if DEBUG
#Preview {
    RehearsalScreen(invitation: PreviewFixtures.invitation(level: .full), startedAt: PreviewFixtures.startedAt,
                    live: PreviewFixtures.liveAtTheDesk)
        .withThePreviewsObjects()
}
#endif
