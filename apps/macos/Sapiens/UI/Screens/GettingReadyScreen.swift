// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct GettingReadyScreen: View {
    let invitation: Invitation
    let failure: SessionEngine.Failure?
    let readiness: ReadinessFacts

    @Environment(SessionEngine.self) private var engine
    @Environment(Readiness.self) private var readinessChecks
    @Environment(AppActions.self) private var actions
    @State private var isConfirmingAnEarlyStart = false

    private var rows: [GettingReadyChecklist.Row] {
        GettingReadyChecklist.rows(at: invitation.level, from: readiness)
    }

    var body: some View {
        ScreenFrame(width: Width.invitationFlow, depth: .glass,
                    actions: ActionBar(text: ScreenAction("Back", perform: engine.backToInvitation),
                                       quiet: ScreenAction("Rehearse alone", perform: engine.beginRehearsal),
                                       primary: ScreenAction("Start session", perform: startSession))) {
            AskerLine(logo: invitation.logoImageData, words: InvitationWording(invitation: invitation).whoIsAsking)
                .padding(.bottom, Spacing.betweenRows)
            ScreenHeading(display: "Getting ready", sub: "About two minutes. You can stop and come back.")
            if let failure {
                failurePanel(failure)
                    .padding(.bottom, Spacing.underTheSub)
            }
            VStack(spacing: 0) {
                ForEach(Array(rows.enumerated()), id: \.element.id) { position, row in
                    if position > 0 { Hairline() }
                    ChecklistRow(mark: row.mark, subject: row.subject, reason: row.reason, everyReasonItMayShow: row.everyReasonItMayShow,
                                 state: state(of: row), details: row.details)
                }
            }
            TimelineView(.everyMinute) { timeline in
                Text(verbatim: SessionStartWording(invitation: invitation, now: timeline.date).howLongItCanRun)
                    .textStyle(.small)
                    .fixedSize(horizontal: false, vertical: true)
            }
            .padding(.top, Spacing.betweenRows)
        }
        .sheet(isPresented: $isConfirmingAnEarlyStart) {
            StartSessionConfirmation(invitation: invitation)
        }
        .onAppear(perform: readinessChecks.startWatching)
        .onDisappear(perform: readinessChecks.stopWatching)
    }

    private func failurePanel(_ failure: SessionEngine.Failure) -> some View {
        let wording = switch failure {
        case .sessionEndedWithoutReport: FailureWording.sessionEndedWithoutReport(under: invitation)
        case .sessionNotBegun, .reportNotSaved: FailureWording.sessionNotBegun
        }
        return VStack(alignment: .leading, spacing: Spacing.unit) {
            StatementPanel(leadIn: wording.leadIn, statement: wording.statement)
            HStack(alignment: .firstTextBaseline, spacing: Spacing.betweenActions) {
                DetailsDisclosure(details: [failure.reason])
                Button("Dismiss", action: engine.dismissFailure)
                    .buttonStyle(.plain)
                    .foregroundStyle(Palette.onGlassSecondary)
                    .textStyle(.small)
            }
        }
    }

    private func state(of row: GettingReadyChecklist.Row) -> ChecklistRow.State {
        switch row.state {
        case .said(let words): .said(words)
        case .action(let title, let action): .action(title, perform: perform(action))
        }
    }

    private func perform(_ action: GettingReadyChecklist.Action) -> () -> Void {
        switch action {
        case .askForAccessibility: readinessChecks.askForAccessibility
        case .showAppInFinder: actions.showAppInFinder
        case .setUpNetworkObserver: readinessChecks.setUpNetworkObserver
        case .openNetworkExtensionSettings: readinessChecks.openNetworkExtensionSettings
        case .turnOnNetworkObserverAgain: readinessChecks.turnOnNetworkObserverAgain
        }
    }

    private func startSession() {
        if SessionStartWording(invitation: invitation, now: .now).asksBeforeStarting {
            isConfirmingAnEarlyStart = true
        } else {
            engine.beginSession()
        }
    }
}

#if DEBUG
#Preview("Standard, first time") {
    GettingReadyScreen(invitation: PreviewFixtures.invitation(level: .standard), failure: nil, readiness: ReadinessFacts())
        .withThePreviewsObjects()
}

#Preview("Full, network observer not set up") {
    GettingReadyScreen(invitation: PreviewFixtures.invitation(level: .full), failure: nil,
                       readiness: ReadinessFacts(canReadKeyboardFocus: true, networkObserver: .notSetUp))
        .withThePreviewsObjects()
}

#Preview("After a session that could not start") {
    GettingReadyScreen(invitation: PreviewFixtures.invitation(), failure: PreviewFixtures.sessionNotBegun,
                       readiness: ReadinessFacts(canReadKeyboardFocus: true))
        .withThePreviewsObjects()
}
#endif
