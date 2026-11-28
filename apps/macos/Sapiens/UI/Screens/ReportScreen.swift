// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct ReportScreen: View {
    let concluded: CoreSession.ConcludedSession
    let reportFile: URL?
    let failure: SessionEngine.Failure?
    let hasALinkSetAside: Bool

    @Environment(SessionEngine.self) private var engine
    @Environment(AppActions.self) private var actions
    @State private var isRemoving = false

    private var isRehearsal: Bool { concluded.report.session.isRehearsal }

    var body: some View {
        ScreenFrame(width: Width.invitationFlow, depth: .deep, title: isRehearsal ? "Rehearsal. Nothing was sent." : "Sapiens",
                    actions: isRehearsal ? rehearsalActions : sessionActions) {
            ScreenHeading(display: isRehearsal ? "This is what would have been reported" : "The session has ended")
            if let reportFile {
                FileLine(words: reportFile.lastPathComponent) { actions.showInFinder(reportFile) }
            }
        }
        .sheet(isPresented: $isRemoving) {
            RemovalScreen()
        }
    }

    private var sessionActions: ActionBar {
        ActionBar(text: ScreenAction("Remove Sapiens from this Mac…") { isRemoving = true },
                  quiet: ScreenAction("Done", perform: engine.leaveReport),
                  primary: reportFile.map { ScreenAction("Send the report…", sharing: $0) })
    }

    private var rehearsalActions: ActionBar {
        ActionBar(quiet: ScreenAction("Rehearse again") {
                      engine.leaveReport()
                      engine.beginRehearsal()
                  },
                  primary: ScreenAction(concluded.report.invitation == nil ? "Done" : "Back to getting ready",
                                        perform: engine.leaveReport))
    }
}

#if DEBUG
#Preview {
    if let concluded = PreviewFixtures.concluded(under: PreviewFixtures.invitation(), isRehearsal: false) {
        ReportScreen(concluded: concluded, reportFile: PreviewFixtures.reportFile, failure: nil, hasALinkSetAside: false)
            .withThePreviewsObjects()
    }
}
#endif
