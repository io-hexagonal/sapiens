// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct NoInvitationScreen: View {
    let failure: SessionEngine.Failure?
    let readiness: ReadinessFacts
    let moving: MoveToApplications.Progress

    @Environment(SessionEngine.self) private var engine
    @Environment(AppActions.self) private var actions
    @Environment(MoveToApplications.self) private var move

    private var moveWording: MoveToApplicationsWording? {
        readiness.isWhereMacOSRunsItsExtensions ? nil
            : MoveToApplicationsWording(progress: moving, isInAReadOnlyPlace: readiness.isInAReadOnlyPlace)
    }

    private var actionBar: ActionBar {
        let quit = ScreenAction(AppMenuWording.quit, perform: actions.quit)
        let isOfferingTheMove = moveWording?.state == .offer(MoveToApplicationsWording.move, .move) || moving == .moving
        let moveIt = ScreenAction(MoveToApplicationsWording.move, perform: move.start)
#if DEBUG
        let rehearse = ScreenAction("Rehearse alone", perform: engine.beginRehearsal)
        return isOfferingTheMove ? ActionBar(text: quit, quiet: rehearse, primary: moveIt) : ActionBar(text: quit, primary: rehearse)
#else
        return isOfferingTheMove ? ActionBar(text: quit, primary: moveIt) : ActionBar(quiet: quit)
#endif
    }

    var body: some View {
        ScreenFrame(width: Width.standingAlone, depth: .glass, actions: actionBar) {
            AssetCatalog.image("Mark")
                .renderingMode(.template)
                .resizable()
                .aspectRatio(contentMode: .fit)
                .foregroundStyle(Palette.ember)
                .frame(width: ImageSize.markOnTheFirstScreen, height: ImageSize.markOnTheFirstScreen)
                .padding(.bottom, Spacing.underTheSub)
                .accessibilityLabel("Sapiens")
            ScreenHeading(display: "Open your invitation link to begin")
            if let moveWording {
                VStack(alignment: .leading, spacing: Spacing.unit * 2) {
                    HStack(alignment: .firstTextBaseline, spacing: Spacing.betweenActions) {
                        Text(verbatim: moveWording.sentence)
                            .textStyle(.reason)
                            .fixedSize(horizontal: false, vertical: true)
                        stateOfTheMove(moveWording.state)
                    }
                    if !moveWording.details.isEmpty { DetailsDisclosure(details: moveWording.details) }
                }
                .padding(.bottom, Spacing.underTheSub)
            }
            if let failure, let wording = FailureWording.panel(for: failure, under: nil) {
                FailurePanel(wording: wording, reason: failure.reason, dismiss: engine.dismissFailure)
            }
        }
    }

    @ViewBuilder private func stateOfTheMove(_ state: MoveToApplicationsWording.State) -> some View {
        switch state {
        case .said(let words):
            Text(verbatim: words).textStyle(.small)
        case .offer(_, .move):
            EmptyView()
        case .offer(let title, let offer):
            Button(title, action: perform(offer))
                .buttonStyle(.plain)
                .foregroundStyle(Palette.ember)
                .textStyle(.reason)
        }
    }

    private func perform(_ offer: MoveToApplicationsWording.Offer) -> () -> Void {
        switch offer {
        case .move: move.start
        case .showInFinder: actions.showAppInFinder
        case .quit: actions.quit
        }
    }
}

#if DEBUG
#Preview {
    NoInvitationScreen(failure: PreviewFixtures.rehearsalEndedWithoutReport, readiness: ReadinessFacts(isInTheApplicationsFolder: false),
                       moving: .notStarted)
        .withThePreviewsObjects()
}
#endif
