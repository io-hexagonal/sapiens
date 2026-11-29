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
        RecordFromEarlierVersions(folder: ApplicationFolder.url).delete()
        let session = CoreSession(writtenBy: ThisBuild.writerOfReports)
        let reports = ReportFiles(directory: ApplicationFolder.url)
        observation = MacObservation(session: session)
        actions = AppActions(reports: reports)
        engine = SessionEngine(session: session, observation: observation, networkCollection: observation.network,
                               reports: reports, heldInvitation: HeldInvitation(folder: ApplicationFolder.url))
        sessionEndQuestion = SessionEndQuestion(engine: engine)
        removal = Removal(reports: reports, applicationFolder: reports.directory,
                          networkObserver: { [readiness] in readiness.facts.networkObserver }, mac: RemovalFromThisMac())
        move = MoveToApplications(copy: ApplicationsFolderCopy(applicationsFolder: ApplicationsFolderCopy.applicationsFolderOfThisMac),
                                  app: Bundle.main.bundleURL, name: Self.nameOfTheApp, reopen: AppReopening.openOnceThisCopyHasQuit,
                                  quit: actions.quit)
        engine.whenASessionEndsOnSchedule = windowRequests.bringForwardWithoutTakingFocus
    }
}
