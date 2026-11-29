// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct SessionPanel: View {
    let screen: Screen
    let coverage: LiveCoverage

    @Environment(SessionEndQuestion.self) private var question
    @Environment(AppActions.self) private var actions
    @Environment(\.openWindow) private var openWindow
    @State private var isConfirmingTheEnd: Bool

    init(screen: Screen, coverage: LiveCoverage, isConfirmingTheEnd: Bool = false) {
        self.screen = screen
        self.coverage = coverage
        _isConfirmingTheEnd = State(initialValue: isConfirmingTheEnd)
    }

    private var wording: SessionPanelWording { SessionPanelWording(screen: screen, coverage: coverage) }

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            if let liveLabel = wording.liveLabel {
                LiveLabel(words: liveLabel)
                KeyValueGrid(rows: wording.rows().map { KeyValueGrid.Row(key: $0.key, value: $0.value, isNew: $0.isNew) })
                    .padding(.top, Spacing.betweenRows)
                if hasALinkSetAside {
                    Text(verbatim: LinkSetAsideWording.duringTheSession)
                        .textStyle(.small)
                        .fixedSize(horizontal: false, vertical: true)
                        .padding(.top, Spacing.betweenRows)
                }
            } else if let statusLine = wording.statusLine {
                Text(verbatim: statusLine)
                    .textStyle(.body)
                    .fixedSize(horizontal: false, vertical: true)
            }
            Group {
                if isConfirmingTheEnd && isInASession {
                    confirmation
                } else {
                    ActionBar(text: textAction, quiet: ScreenAction(AppMenuWording.open, shortcut: .none, perform: openSapiens))
                }
            }
            .padding(.top, Spacing.aboveAPanelsText)
        }
        .padding(Spacing.insideAPanel)
        .frame(width: Width.menuBarPanel, alignment: .leading)
        .windowGlass(.glass)
        .onDisappear { isConfirmingTheEnd = false }
    }

    private var isInASession: Bool {
        if case .session = screen { true } else { false }
    }

    private var hasALinkSetAside: Bool {
        if case .session(_, _, _, hasALinkSetAside: true) = screen { true } else { false }
    }

    private var textAction: ScreenAction {
        switch screen {
        case .session: ScreenAction(SessionEndWording.ask) { isConfirmingTheEnd = true }
        case .rehearsal: ScreenAction(SessionEndWording.endTheRehearsal, perform: question.endTheSession)
        case .noInvitation, .invited, .gettingReady, .linkRefused, .rehearsalReport, .report: ScreenAction(AppMenuWording.quit, perform: actions.quit)
        }
    }

    private var confirmation: some View {
        let endWording = SessionEndWording(occasion: .endingNow)
        return VStack(alignment: .leading, spacing: Spacing.unit) {
            Hairline().padding(.bottom, Spacing.betweenRows)
            Text(verbatim: endWording.question).textStyle(.bodyEmphasis)
            TimelineView(.everyMinute) { context in
                Text(verbatim: SessionWording.whatTheReportWillSay(endingAt: context.date))
                    .textStyle(.reason)
                    .fixedSize(horizontal: false, vertical: true)
            }
            ActionBar(quiet: ScreenAction(endWording.end, shortcut: .none) {
                          isConfirmingTheEnd = false
                          question.endTheSession()
                      },
                      primary: ScreenAction(endWording.keep) { isConfirmingTheEnd = false })
                .padding(.top, Spacing.betweenRows)
        }
        .onExitCommand { isConfirmingTheEnd = false }
    }

    private func openSapiens() {
        openWindow(id: WindowRequests.idOfTheSessionWindow)
        actions.activate()
    }
}

#if DEBUG
#Preview {
    SessionPanel(screen: .session(PreviewFixtures.invitation(), startedAt: PreviewFixtures.startedAt, endsAt: PreviewFixtures.endsAt,
                                  hasALinkSetAside: false),
                 coverage: PreviewFixtures.coverageWhenASecondDisplayIsPluggedIn)
        .withThePreviewsObjects()
}
#endif
