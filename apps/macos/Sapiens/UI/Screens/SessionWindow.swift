// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct SessionWindow: View {
    private static let secondsOfTheCrossFade = 0.2

    let screen: Screen
    let readiness: ReadinessFacts
    let coverage: LiveCoverage
    var moving = MoveToApplications.Progress.notStarted
    var sending = ReportSending.notAskedFor

    @Environment(\.accessibilityReduceMotion) private var reducesMotion
    @Environment(Removal.self) private var removal
    @Environment(MoveToApplications.self) private var move

    var body: some View {
        @Bindable var removal = removal
        @Bindable var move = move
        content
            .sheet(isPresented: $move.isConfirmingReplacement) {
                if case .confirmingReplacement(let replacement) = move.progress {
                    ReplaceInApplicationsConfirmation(whatIsReplaced: MoveToApplicationsWording.whatIsReplaced(in: replacement),
                                                      replace: move.replaceTheOtherCopy, keep: move.keepTheOtherCopy)
                }
            }
            .preferredColorScheme(.dark)
            .toolbarBackgroundVisibility(.hidden, for: .windowToolbar)
            .animation(reducesMotion ? nil : .easeInOut(duration: Self.secondsOfTheCrossFade), value: screen)
            .sheet(isPresented: $removal.isAsked) {
                RemovalScreen(progress: removal.progress)
            }
    }

    @ViewBuilder private var content: some View {
        switch screen {
        case .noInvitation(let failure):
            NoInvitationScreen(failure: failure, readiness: readiness, moving: moving)
        case .invited(let invitation):
            InvitedScreen(invitation: invitation)
        case .gettingReady(let invitation, let failure):
            GettingReadyScreen(invitation: invitation, failure: failure, readiness: readiness, moving: moving)
        case .linkRefused(let refusal, let earlierInvitation):
            LinkRefusedScreen(refusal: refusal, earlierInvitation: earlierInvitation)
        case .rehearsal(_, let startedAt):
            RehearsalScreen(startedAt: startedAt, coverage: coverage)
        case .session(let invitation, let startedAt, let endsAt, let hasALinkSetAside):
            SessionScreen(invitation: invitation, startedAt: startedAt, endsAt: endsAt, hasALinkSetAside: hasALinkSetAside, coverage: coverage)
        case .rehearsalReport(let report, let reportFile, let failure):
            ReportScreen(report: report, reportFile: reportFile, failure: failure, hasALinkSetAside: false)
        case .report(let report, let reportFile, let failure, let hasALinkSetAside):
            ReportScreen(report: report, reportFile: reportFile, failure: failure, hasALinkSetAside: hasALinkSetAside, sending: sending)
        }
    }
}

#if DEBUG
#Preview {
    SessionWindow(screen: .invited(PreviewFixtures.invitation()), readiness: PreviewFixtures.readiness, coverage: PreviewFixtures.coverageBeforeTheFirstSecond)
        .withThePreviewsObjects()
}
#endif
