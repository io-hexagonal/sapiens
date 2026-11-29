// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct StartSessionConfirmation: View {
    let invitation: Invitation

    @Environment(SessionEngine.self) private var engine
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        ScreenFrame(width: Width.standingAlone, depth: .glass,
                    actions: ActionBar(quiet: ScreenAction("Start now anyway", shortcut: .none) {
                                           dismiss()
                                           engine.beginSession()
                                       },
                                       primary: ScreenAction("Not now") { dismiss() })) {
            let wording = SessionStartWording(invitation: invitation, now: .now)
            HStack(alignment: .firstTextBaseline, spacing: Spacing.besideAServiceMark) {
                Image(systemName: "exclamationmark.triangle.fill")
                    .foregroundStyle(Palette.ember)
                    .accessibilityHidden(true)
                Text(verbatim: wording.questionBeforeStartingEarly)
                    .textStyle(.title)
                    .foregroundStyle(Palette.ember)
                    .fixedSize(horizontal: false, vertical: true)
            }
            .accessibilityElement(children: .combine)
            .accessibilityAddTraits(.isHeader)
            .padding(.bottom, Spacing.betweenRows)
            Text(verbatim: wording.whatToWeighBeforeStarting)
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
