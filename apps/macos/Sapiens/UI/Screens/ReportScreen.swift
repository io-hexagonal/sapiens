// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct ReportScreen: View {
    let report: ReportTheCandidateSees
    let reportFile: URL?
    let failure: SessionEngine.Failure?
    let hasALinkSetAside: Bool
    var sending = ReportSending.notAskedFor

    @Environment(SessionEngine.self) private var engine
    @Environment(ReportNotSavedAsking.self) private var question
    @Environment(AppActions.self) private var actions
    @Environment(Removal.self) private var removal

    private var isRehearsal: Bool { report.session.isRehearsal }

    var body: some View {
        ScreenFrame(width: Width.invitationFlow, depth: .glass, title: isRehearsal ? "Rehearsal. Nothing was sent." : "Sapiens",
                    actions: isRehearsal ? rehearsalActions : sessionActions) {
            if !isRehearsal, let invitation = report.invitation {
                AskerLine(logo: invitation.logoImageData, words: InvitationWording(invitation: invitation).whoIsAsking)
                    .padding(.bottom, Spacing.betweenRows)
            }
            ScreenHeading(display: display, sub: CoverageWording(session: report.session).inWords())
            whatWasNotCovered
            if isRehearsal {
                if let failure {
                    notSaved(failure)
                        .padding(.top, Spacing.underTheSub)
                }
            } else if let invitation = report.invitation {
                StatementPanel(statement: SealedReportWording(invitation: invitation).whoCanOpenIt)
                    .padding(.top, Spacing.underTheSub)
                whereTheReportIs(sealedFor: invitation)
                    .padding(.top, Spacing.betweenRows)
            }
            if hasALinkSetAside {
                Text(verbatim: LinkSetAsideWording.onTheReport)
                    .textStyle(.reason)
                    .padding(.top, Spacing.unit * 2)
            }
#if DEBUG
            if failure == nil, reportFile != nil {
                DevelopmentBuildAction(title: "Read it as the interviewer") {
                    engine.reportAsTheCoreWroteIt.map(actions.readAsTheInterviewer)
                }
                    .padding(.top, Spacing.underTheSub)
            }
#endif
        }
        .sheet(isPresented: isAskedBeforeQuitting) {
            ReportNotSavedConfirmation(wording: ReportNotSavedWording(invitation: report.invitation),
                                       saveItElsewhere: { question.saveItElsewhere(askingWhereWith: actions.askWhereToSave(suggestedName:isSealed:)) },
                                       quitWithoutTheReport: question.quitWithoutTheReport, keepSapiensOpen: question.keepSapiensOpen)
        }
        .onDisappear(perform: question.keepSapiensOpen)
    }

    private var isAskedBeforeQuitting: Binding<Bool> {
        Binding(get: { question.isAsked }, set: { if !$0 { question.keepSapiensOpen() } })
    }

    private var display: String {
        switch (isRehearsal, failure) {
        case (false, _): "The session has ended"
        case (true, nil): "Sapiens works on this Mac"
        case (true, _): "The rehearsal has ended"
        }
    }

    @ViewBuilder private var whatWasNotCovered: some View {
        if report.notCovered.isEmpty {
            Text(verbatim: CoverageWording.everythingWasCovered)
                .textStyle(.body)
        } else {
            NotCoveredList(heading: CoverageWording.notCovered, blindSpots: report.notCovered)
        }
    }

    private func notSaved(_ failure: SessionEngine.Failure) -> some View {
        VStack(alignment: .leading, spacing: Spacing.unit) {
            Text(verbatim: ReportNotSavedWording.onThisMac).textStyle(.body)
            DetailsDisclosure(details: [failure.reason])
        }
    }

    @ViewBuilder private func whereTheReportIs(sealedFor invitation: Invitation) -> some View {
        if let failure {
            notSaved(failure)
        } else if let reportFile {
            let wording = SealedReportWording(invitation: invitation)
            VStack(alignment: .leading, spacing: Spacing.unit) {
                FileLine(words: "Saved as \(reportFile.lastPathComponent)")
                Text(verbatim: wording.howItIsSent(sending))
                    .textStyle(sending == .noDraftOnThisMac ? .reason : .small)
                    .textSelection(.enabled)
                    .fixedSize(horizontal: false, vertical: true)
                FileLine(words: wording.howToSendItByHand(sending)) {
                    actions.showInFinder(reportFile)
                }
            }
        }
    }

    private var sessionActions: ActionBar {
        if failure != nil { return ActionBar(quiet: tryAgain, primary: saveItElsewhere) }
        return ActionBar(text: ScreenAction(AppMenuWording.removeFromThisMac, perform: removal.ask),
                  quiet: ScreenAction("Done", perform: engine.leaveReport),
                  primary: sendTheReport)
    }

    private var rehearsalActions: ActionBar {
        let leave = ScreenAction(report.invitation == nil ? "Done" : "Back to getting ready", perform: engine.leaveReport)
        if failure != nil { return ActionBar(text: leave, quiet: tryAgain, primary: saveItElsewhere) }
#if DEBUG
        return ActionBar(quiet: ScreenAction("Rehearse again") {
                             engine.leaveReport()
                             engine.beginRehearsal()
                         },
                         primary: leave)
#else
        return ActionBar(primary: leave)
#endif
    }

    private var sendTheReport: ScreenAction? {
        guard reportFile != nil, report.invitation != nil else { return nil }
        return ScreenAction("Send the report…") { engine.sendTheReport(openingADraftWith: actions.openAnEmailDraft(attaching:under:)) }
    }

    private var tryAgain: ScreenAction {
        ScreenAction("Try again", perform: engine.saveReportAgain)
    }

    private var saveItElsewhere: ScreenAction {
        ScreenAction(ReportNotSavedWording.saveItElsewhere) { engine.saveTheReportElsewhere(askingWhereWith: actions.askWhereToSave(suggestedName:isSealed:)) }
    }
}

#if DEBUG
#Preview("Report") {
    ReportScreen(report: ReportTheCandidateSees(of: PreviewFixtures.reportOfASession), reportFile: PreviewFixtures.reportFile, failure: nil, hasALinkSetAside: false)
        .withThePreviewsObjects()
}

#Preview("Rehearsal report") {
    ReportScreen(report: ReportTheCandidateSees(of: PreviewFixtures.reportOfARehearsal), reportFile: PreviewFixtures.rehearsalFile, failure: nil,
                 hasALinkSetAside: false)
        .withThePreviewsObjects()
}
#endif
