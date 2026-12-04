// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

final class AppObjects {
    let observation: MacObservation
    let engine: SessionEngine
    let sessionEndAsking: SessionEndAsking
    let reportNotSavedAsking: ReportNotSavedAsking
    let quitting: Quitting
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
        engine = SessionEngine(session: session, observation: ObservationMacOSMustNotNapThrough(observation), reports: reports,
                               heldInvitation: HeldInvitation(folder: ApplicationSupportFolder.url))
        sessionEndAsking = SessionEndAsking(engine: engine)
        reportNotSavedAsking = ReportNotSavedAsking(engine: engine)
        quitting = Quitting(engine: engine, sessionEndAsking: sessionEndAsking, reportNotSavedAsking: reportNotSavedAsking,
                            bringTheWindowForward: windowRequests.open)
        removal = Removal(applicationSupportFolder: ApplicationSupportFolder.url,
                          networkObserver: { [readiness] in readiness.facts.networkObserver }, mac: MacRemovalSteps())
        move = MoveToApplications(copy: ApplicationsFolderCopy(applicationsFolder: ApplicationsFolderCopy.applicationsFolderOfThisMac),
                                  app: Bundle.main.bundleURL, name: Self.nameOfTheApp, reopen: AppReopening.openOnceThisCopyHasQuit,
                                  quit: actions.quit)
        engine.whenASessionEndsOnSchedule = windowRequests.bringForwardWithoutTakingFocus
    }
}
