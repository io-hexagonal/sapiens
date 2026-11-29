// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

final class AppObjects {
    let observation: MacObservation
    let engine: SessionEngine
    let sessionEndQuestion: SessionEndQuestion
    let readiness = Readiness()
    let windowRequests = WindowRequests()
    let actions: AppActions
    let removal: Removal
    let move: MoveToApplications

    private static let nameOfTheApp = "Sapiens"

    init() {
        RecordFromEarlierVersions(folder: ApplicationSupportFolder.url).delete()
        let session = CoreSession(writtenBy: ThisBuild.writerOfReports)
        let reports = ReportFiles(folder: ApplicationSupportFolder.url)
        observation = MacObservation(session: session)
        actions = AppActions(reports: reports)
        engine = SessionEngine(session: session, observation: observation, reports: reports,
                               heldInvitation: HeldInvitation(folder: ApplicationSupportFolder.url))
        sessionEndQuestion = SessionEndQuestion(engine: engine)
        removal = Removal(reports: reports, applicationSupportFolder: reports.folder,
                          networkObserver: { [readiness] in readiness.facts.networkObserver }, mac: RemovalFromThisMac())
        move = MoveToApplications(copy: ApplicationsFolderCopy(applicationsFolder: ApplicationsFolderCopy.applicationsFolderOfThisMac),
                                  app: Bundle.main.bundleURL, name: Self.nameOfTheApp, reopen: AppReopening.openOnceThisCopyHasQuit,
                                  quit: actions.quit)
        engine.whenASessionEndsOnSchedule = windowRequests.bringForwardWithoutTakingFocus
    }
}
