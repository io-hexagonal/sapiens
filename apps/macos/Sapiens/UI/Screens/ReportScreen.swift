// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct ReportScreen: View {
    let concluded: CoreSession.ConcludedSession
    let reportFile: URL?
    let failure: SessionEngine.Failure?
    let hasALinkSetAside: Bool
    var isShowingTheOtherApps = false

    @Environment(SessionEngine.self) private var engine
    @Environment(AppActions.self) private var actions
    @State private var isRemoving = false

    private var report: SessionReport { concluded.report }
    private var isRehearsal: Bool { report.session.isRehearsal }

    var body: some View {
        ScreenFrame(width: Width.invitationFlow, depth: .deep, title: isRehearsal ? "Rehearsal. Nothing was sent." : "Sapiens",
                    actions: isRehearsal ? rehearsalActions : sessionActions) {
            if !isRehearsal, let invitation = report.invitation {
                AskerLine(logo: invitation.logoImageData, words: InvitationWording(invitation: invitation).whoIsAsking)
                    .padding(.bottom, Spacing.betweenRows)
            }
            heading
            ReportBody(report: report, placesEachFinding: isRehearsal, isShowingTheOtherApps: isShowingTheOtherApps)
            whereTheReportIs
                .padding(.top, Spacing.underTheSub)
            if hasALinkSetAside {
                Text("Another invitation was opened. It opens when you leave this report.")
                    .textStyle(.reason)
                    .padding(.top, Spacing.unit * 2)
            }
        }
        .sheet(isPresented: $isRemoving) {
            RemovalScreen()
        }
    }

    @ViewBuilder private var heading: some View {
        if isRehearsal {
            ScreenHeading(display: "This is what would have been reported")
        } else {
            ScreenHeading(display: "The session has ended",
                          sub: report.invitation.map { "This is the report \($0.interviewer) will read. It is on this Mac until you send it." })
        }
    }

    @ViewBuilder private var whereTheReportIs: some View {
        if let failure {
            VStack(alignment: .leading, spacing: Spacing.unit) {
                Text("The report could not be saved on this Mac.").textStyle(.body)
                DetailsDisclosure(details: [failure.reason])
            }
        } else if let reportFile {
            FileLine(words: isRehearsal ? "Saved with your rehearsals" : reportFile.lastPathComponent) {
                actions.showInFinder(reportFile)
            }
        }
    }

    private var sessionActions: ActionBar {
        if failure != nil {
            return ActionBar(quiet: ScreenAction("Try again", perform: engine.saveReportAgain),
                             primary: ScreenAction("Save it elsewhere…", perform: saveElsewhere))
        }
        return ActionBar(text: ScreenAction("Remove Sapiens from this Mac…") { isRemoving = true },
                         quiet: ScreenAction("Done", perform: engine.leaveReport),
                         primary: reportFile.map { ScreenAction("Send the report…", sharing: $0) })
    }

    private var rehearsalActions: ActionBar {
        ActionBar(text: failure.map { _ in ScreenAction("Try again", perform: engine.saveReportAgain) },
                  quiet: ScreenAction("Rehearse again") {
                      engine.leaveReport()
                      engine.beginRehearsal()
                  },
                  primary: ScreenAction(report.invitation == nil ? "Done" : "Back to getting ready", perform: engine.leaveReport))
    }

    private func saveElsewhere() {
        guard let name = engine.nameOfTheReportFile, let file = actions.askWhereToSave(suggestedName: name) else { return }
        engine.saveReport(to: file)
    }
}

#if DEBUG
#Preview("Report") {
    ReportScreen(concluded: PreviewFixtures.reportOfASession, reportFile: PreviewFixtures.reportFile, failure: nil, hasALinkSetAside: false)
        .withThePreviewsObjects()
}

#Preview("Rehearsal report") {
    ReportScreen(concluded: PreviewFixtures.reportOfARehearsal, reportFile: PreviewFixtures.rehearsalFile, failure: nil,
                 hasALinkSetAside: false)
        .withThePreviewsObjects()
}
#endif
