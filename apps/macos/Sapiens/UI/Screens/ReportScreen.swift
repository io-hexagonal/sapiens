// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct ReportScreen: View {
    let concluded: CoreSession.ConcludedSession
    let reportFile: URL?
    let failure: SessionEngine.Failure?
    let hasALinkSetAside: Bool

    @Environment(SessionEngine.self) private var engine
    @Environment(AppActions.self) private var actions
    @Environment(Removal.self) private var removal

    private var report: SessionReport { concluded.report }
    private var isRehearsal: Bool { report.session.isRehearsal }

    var body: some View {
        ScreenFrame(width: Width.invitationFlow, depth: .glass, title: isRehearsal ? "Rehearsal. Nothing was sent." : "Sapiens",
                    actions: isRehearsal ? rehearsalActions : sessionActions) {
            if !isRehearsal, let invitation = report.invitation {
                AskerLine(logo: invitation.logoImageData, words: InvitationWording(invitation: invitation).whoIsAsking)
                    .padding(.bottom, Spacing.betweenRows)
            }
            ScreenHeading(display: display, sub: CoverageWording(report: report).inWords())
            whatWasNotCovered
            if isRehearsal {
                if let failure {
                    notSaved(failure)
                        .padding(.top, Spacing.underTheSub)
                }
            } else {
                StatementPanel(statement: whoReadsIt)
                    .padding(.top, Spacing.underTheSub)
                whereTheReportIs
                    .padding(.top, Spacing.betweenRows)
            }
            if hasALinkSetAside {
                Text(verbatim: LinkSetAsideWording.onTheReport)
                    .textStyle(.reason)
                    .padding(.top, Spacing.unit * 2)
            }
#if DEBUG
            if failure == nil, let reportFile {
                DevelopmentBuildAction(title: "Read it as the interviewer") { actions.readAsTheInterviewer(reportFile) }
                    .padding(.top, Spacing.underTheSub)
            }
#endif
        }
    }

    private var display: String {
        switch (isRehearsal, failure) {
        case (false, _): "The session has ended"
        case (true, nil): "Sapiens works on this Mac"
        case (true, _): "The rehearsal has ended"
        }
    }

    private var whoReadsIt: String {
        let reader = report.invitation?.interviewer ?? "The interviewer"
        return "\(reader) reads the report once you send it."
    }

    @ViewBuilder private var whatWasNotCovered: some View {
        if report.notCovered.isEmpty {
            Text("Everything was covered.")
                .textStyle(.body)
        } else {
            NotCoveredList(heading: "Not covered", blindSpots: report.notCovered)
        }
    }

    private func notSaved(_ failure: SessionEngine.Failure) -> some View {
        VStack(alignment: .leading, spacing: Spacing.unit) {
            Text("The report could not be saved on this Mac.").textStyle(.body)
            DetailsDisclosure(details: [failure.reason])
        }
    }

    @ViewBuilder private var whereTheReportIs: some View {
        if let failure {
            notSaved(failure)
        } else if let reportFile {
            FileLine(words: "Saved as \(reportFile.lastPathComponent)") {
                actions.showInFinder(reportFile)
            }
        }
    }

    private var sessionActions: ActionBar {
        if failure != nil { return ActionBar(quiet: tryAgain, primary: saveItElsewhere) }
        return ActionBar(text: ScreenAction("Remove Sapiens from this Mac…", perform: removal.ask),
                  quiet: ScreenAction("Done", perform: engine.leaveReport),
                  primary: reportFile.map { ScreenAction("Send the report…", sharing: $0) })
    }

    private var rehearsalActions: ActionBar {
        let leave = ScreenAction(report.invitation == nil ? "Done" : "Back to getting ready", perform: engine.leaveReport)
        if failure != nil { return ActionBar(text: leave, quiet: tryAgain, primary: saveItElsewhere) }
        return ActionBar(quiet: ScreenAction("Rehearse again") {
                             engine.leaveReport()
                             engine.beginRehearsal()
                         },
                         primary: leave)
    }

    private var tryAgain: ScreenAction {
        ScreenAction("Try again", perform: engine.saveReportAgain)
    }

    private var saveItElsewhere: ScreenAction {
        ScreenAction("Save it elsewhere…") {
            guard let name = engine.nameOfTheReportFile, let file = actions.askWhereToSave(suggestedName: name) else { return }
            engine.saveReport(to: file)
        }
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
