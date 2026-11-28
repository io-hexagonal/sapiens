// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct LinkRefusedScreen: View {
    let refusal: LinkRefusal
    let earlierInvitation: Invitation?

    @Environment(SessionEngine.self) private var engine

    private var backTitle: String {
        earlierInvitation.map { "Back to \($0.company)'s invitation" } ?? "Close"
    }

    var body: some View {
        let wording = LinkRefusalWording(refusal)
        ScreenFrame(width: Width.standingAlone, depth: .glass,
                    actions: ActionBar(primary: ScreenAction(backTitle, perform: engine.dismissRefusedLink))) {
            ScreenHeading(display: "This link could not be opened", sub: "\(wording.whatIsWrong) \(wording.whatToDo)")
            DetailsDisclosure(details: refusal.problems)
        }
    }
}

#if DEBUG
#Preview {
    LinkRefusedScreen(refusal: PreviewFixtures.refusals[1], earlierInvitation: PreviewFixtures.invitation())
        .withThePreviewsObjects()
}
#endif
