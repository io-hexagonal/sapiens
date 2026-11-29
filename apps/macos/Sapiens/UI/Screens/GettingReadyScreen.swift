// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct GettingReadyScreen: View {
    let invitation: Invitation
    let failure: SessionEngine.Failure?
    let readiness: ReadinessFacts
    var moving = MoveToApplications.Progress.notStarted

    @Environment(SessionEngine.self) private var engine
    @Environment(Readiness.self) private var readinessChecks
    @Environment(AppActions.self) private var actions
    @Environment(MoveToApplications.self) private var move
    @State private var question: SessionStartQuestion?

    private var rows: [GettingReadyChecklist.Row] {
        GettingReadyChecklist.rows(at: invitation.level, from: readiness, moving: moving)
    }

    private var actionBar: ActionBar {
        let back = ScreenAction("Back", shortcut: .cancel, perform: engine.backToInvitation)
        let start = ScreenAction("Start session", perform: startSession)
#if DEBUG
        return ActionBar(text: back, quiet: ScreenAction("Rehearse alone", perform: engine.beginRehearsal), primary: start)
#else
        return ActionBar(text: back, primary: start)
#endif
    }

    var body: some View {
        ScreenFrame(width: Width.invitationFlow, depth: .glass, actions: actionBar) {
            AskerLine(logo: invitation.logoImageData, words: InvitationWording(invitation: invitation).whoIsAsking)
                .padding(.bottom, Spacing.betweenRows)
            ScreenHeading(display: "Getting ready", sub: "About two minutes. You can stop and come back.")
            if let failure, let wording = FailureWording.panel(for: failure, under: invitation) {
                FailurePanel(wording: wording, reason: failure.reason, dismiss: engine.dismissFailure)
                    .padding(.bottom, Spacing.underTheSub)
            }
            VStack(spacing: 0) {
                ForEach(Array(rows.enumerated()), id: \.element.id) { position, row in
                    if position > 0 { Hairline() }
                    ChecklistRow(mark: row.mark, subject: row.subject, reason: row.reason, everyReasonItMayShow: row.everyReasonItMayShow,
                                 state: state(of: row), details: row.details, steps: row.steps, guidance: row.guidance,
                                 everyGuidanceItMayShow: row.everyGuidanceItMayShow,
                                 quietAction: row.quietAction.map { ChecklistRow.QuietAction(title: $0.title, perform: perform($0.action)) })
                }
            }
            TimelineView(.everyMinute) { timeline in
                Text(verbatim: [SessionStartWording(invitation: invitation, now: timeline.date).howLongItCanRun, whatCanStartWithout]
                        .compactMap { $0 }.joined(separator: " "))
                    .textStyle(.small)
                    .fixedSize(horizontal: false, vertical: true)
            }
            .padding(.top, Spacing.betweenRows)
        }
        .sheet(item: $question) { question in
            StartSessionConfirmation(question: question)
        }
        .onAppear { readinessChecks.startWatching(gettingReadyFor: invitation.level) }
        .onDisappear(perform: readinessChecks.stopWatching)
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
        case .askForScreenRecording: readinessChecks.askForScreenRecording
        case .moveToApplications: move.start
        case .showAppInFinder: actions.showAppInFinder
        case .quit: actions.quit
        case .setUpNetworkObserver: readinessChecks.setUpNetworkObserver
        case .openNetworkExtensionSettings: readinessChecks.openNetworkExtensionSettings
        case .allowFiltering: readinessChecks.allowFiltering
        case .checkAgain: readinessChecks.checkAgain
        }
    }

    private var whatCanStartWithout: String? {
        SessionStartQuestion.isWithoutTheNetworkObserver(at: invitation.level, readiness.networkObserver)
            ? SessionStartQuestion.startingWithoutTheNetworkObserverIsPossible : nil
    }

    private func startSession() {
        if let question = SessionStartQuestion.before(SessionStartWording(invitation: invitation, now: .now),
                                                      networkObserver: readiness.networkObserver) {
            self.question = question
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
                       readiness: ReadinessFacts(canReadKeyboardFocus: true, canReadWhetherWindowsHideFromCapture: true,
                                                 networkObserver: .notSetUp))
        .withThePreviewsObjects()
}

#Preview("After a session that could not start") {
    GettingReadyScreen(invitation: PreviewFixtures.invitation(), failure: PreviewFixtures.sessionNotBegun,
                       readiness: ReadinessFacts(canReadKeyboardFocus: true, canReadWhetherWindowsHideFromCapture: true))
        .withThePreviewsObjects()
}
#endif
