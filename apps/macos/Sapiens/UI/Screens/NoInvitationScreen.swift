// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct NoInvitationScreen: View {
    let failure: SessionEngine.Failure?
    let isInTheApplicationsFolder: Bool

    @Environment(SessionEngine.self) private var engine
    @Environment(AppActions.self) private var actions

    var body: some View {
        ScreenFrame(width: Width.standingAlone, depth: .glass,
                    actions: ActionBar(text: ScreenAction("Quit Sapiens", perform: actions.quit),
                                       primary: ScreenAction("Rehearse alone", perform: engine.beginRehearsal))) {
            AssetCatalog.image("Mark")
                .renderingMode(.template)
                .resizable()
                .aspectRatio(contentMode: .fit)
                .foregroundStyle(Palette.ember)
                .frame(width: ImageSize.markOnTheFirstScreen, height: ImageSize.markOnTheFirstScreen)
                .padding(.bottom, Spacing.underTheSub)
                .accessibilityLabel("Sapiens")
            ScreenHeading(display: "Open your invitation link to begin")
            if !isInTheApplicationsFolder {
                HStack(alignment: .firstTextBaseline, spacing: Spacing.betweenActions) {
                    Text("Sapiens is not in your Applications folder. Move it there, then open it again.")
                        .textStyle(.reason)
                        .fixedSize(horizontal: false, vertical: true)
                    Button("Show in Finder", action: actions.showAppInFinder)
                        .buttonStyle(.plain)
                        .foregroundStyle(Palette.onGlass)
                        .textStyle(.reason)
                }
                .padding(.bottom, Spacing.underTheSub)
            }
            if let failure {
                StatementPanel(leadIn: FailureWording.rehearsalEndedWithoutReport.leadIn,
                               statement: FailureWording.rehearsalEndedWithoutReport.statement)
                DetailsDisclosure(details: [failure.reason])
                    .padding(.top, Spacing.unit)
            }
        }
    }
}

#if DEBUG
#Preview {
    NoInvitationScreen(failure: PreviewFixtures.rehearsalEndedWithoutReport, isInTheApplicationsFolder: false)
        .withThePreviewsObjects()
}
#endif
