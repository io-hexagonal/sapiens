// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class SessionEngineTests: XCTestCase {
    private final class ObservationThatAnswersEveryOriginAsInstalled: SessionObservation {
        private(set) var levelsStartedAt: [ObservationLevel] = []
        private(set) var timesStopped = 0
        private(set) var appsWhoseOriginWasAsked: [String] = []

        var timesStarted: Int { levelsStartedAt.count }

        func start(at level: ObservationLevel) { levelsStartedAt.append(level) }
        func stop() { timesStopped += 1 }

        private let session: CoreSession

        init(session: CoreSession) {
            self.session = session
        }

        func answerWhatTheRulesAskAboutOrigins() throws -> Bool {
            try session.learnTheOriginsWantedNow { app in
                appsWhoseOriginWasAsked.append(app)
                return Origin(signature: .developer)
            }
        }
    }

    private static let start = Date(timeIntervalSince1970: 0)

    private var directory: URL!
    private var session: CoreSession!
    private var observation: ObservationThatAnswersEveryOriginAsInstalled!
    private var timeNow = SessionEngineTests.start
    private var engine: SessionEngine!

    override func setUpWithError() throws {
        directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        timeNow = Self.start
        engine = makeEngine(savingReportsIn: directory)
    }

    override func tearDownWithError() throws {
        engine = nil
        try? FileManager.default.removeItem(at: directory)
    }

    private func makeEngine(savingReportsIn directory: URL) -> SessionEngine {
        session = CoreSession(writtenBy: .example)
        observation = ObservationThatAnswersEveryOriginAsInstalled(session: session)
        return SessionEngine(session: session, observation: observation,
                             reports: ReportFiles(folder: directory), heldInvitation: HeldInvitation(folder: directory),
                             now: { [unowned self] in self.timeNow })
    }

    private func concludeTheSessionBehindTheEnginesBack() throws {
        _ = try session.conclude(endedAt: timeNow, endedBy: .candidate)
    }

    private func receive(_ invitation: Invitation) throws {
        engine.receive(link: try XCTUnwrap(URL(string: invitation.asLink())))
    }

    private func getReady(for invitation: Invitation) throws {
        try receive(invitation)
        engine.agree()
    }

    private func concludedSession(file: StaticString = #filePath, line: UInt = #line) throws -> CoreSession.ConcludedSession {
        guard case .finished(let concluded) = engine.state else {
            XCTFail("not finished: \(engine.state), \(String(describing: engine.failure))", file: file, line: line)
            throw XCTSkip("no report to look at")
        }
        return concluded
    }

    private func snapshotOfAWindowThatHidesFromCapture() -> SecondSnapshot {
        var snapshot = SecondSnapshot.quietWithTheNetworkInView()
        snapshot.windows = [WindowFact(app: "Helper", width: 480, height: 320, isHiddenFromCapture: true)]
        return snapshot
    }

    func testAnInvitationLinkMakesTheCandidateInvited() throws {
        XCTAssertEqual(engine.state, .noInvitation)
        try receive(.example())
        XCTAssertEqual(engine.state, .invited(.example()))
        XCTAssertFalse(engine.isSessionRunning)
        XCTAssertEqual(observation.timesStarted, 0, "an invitation alone starts nothing")
    }

    func testARefusedLinkCarriesItsReasonAndTakesNothingAway() throws {
        engine.receive(link: try XCTUnwrap(URL(string: "sapiens://invite/not-an-invitation")))
        guard case .linkRefused(let refusal, nil) = engine.state else { return XCTFail("\(engine.state)") }
        XCTAssertEqual(refusal.reason, .unreadable)

        try receive(.example())
        engine.receive(link: try XCTUnwrap(URL(string: Invitation.example(minutes: 481).asLink())))
        guard case .linkRefused(let refusalOfTheSecond, let earlierInvitation) = engine.state else { return XCTFail("\(engine.state)") }
        XCTAssertEqual(refusalOfTheSecond.reason, .invalid)
        XCTAssertTrue(refusalOfTheSecond.problems.contains { $0.contains("minutes must be 5 to 480") }, "\(refusalOfTheSecond)")
        XCTAssertEqual(earlierInvitation, .example())

        engine.receive(link: try XCTUnwrap(URL(string: "https://example.com/")))
        XCTAssertEqual(engine.state, .linkRefused(LinkRefusal(reason: .missing, problems: ["the link is not an invitation link"]),
                                                  earlierInvitation: .example()))

        engine.dismissRefusedLink()
        XCTAssertEqual(engine.state, .invited(.example()))
    }

    func testALinkOpenedDuringASessionOpensWhenTheReportIsLeft() throws {
        try getReady(for: .example())
        engine.beginSession()
        let running = engine.state
        let later = Invitation.example(title: "Another interview")
        let linkToTheLaterInvitation = try XCTUnwrap(URL(string: later.asLink()))
        engine.receive(link: linkToTheLaterInvitation)
        XCTAssertEqual(engine.state, running)
        XCTAssertEqual(engine.linkSetAside, linkToTheLaterInvitation)

        engine.endSession()
        _ = try concludedSession()
        engine.leaveReport()
        XCTAssertEqual(engine.state, .invited(later))
        XCTAssertNil(engine.linkSetAside)
    }

    func testALinkOpenedWhileTheReportIsShownIsSetAside() throws {
        engine.beginRehearsal()
        engine.endSession()
        let report = engine.state
        engine.receive(link: try XCTUnwrap(URL(string: "https://example.com/")))
        XCTAssertEqual(engine.state, report)
        engine.leaveReport()
        XCTAssertEqual(engine.state, .linkRefused(LinkRefusal(reason: .missing, problems: ["the link is not an invitation link"]),
                                                  earlierInvitation: nil))
    }

    func testASessionBeginsUnderItsInvitationAndEndsWhenTheCandidateEndsIt() throws {
        try getReady(for: .example())
        engine.beginSession()
        XCTAssertEqual(engine.state, .inSession(.example(), startedAt: Self.start))
        XCTAssertTrue(engine.isSessionRunning)
        XCTAssertEqual(observation.timesStarted, 1)

        _ = try session.observe(SecondSnapshot.quietWithTheNetworkInView(), environment: .withNothingOutOfView())
        timeNow = Self.start.addingTimeInterval(125)
        engine.endSession()

        let report = try concludedSession().report
        XCTAssertEqual(report.invitation, .example())
        XCTAssertEqual(report.session.startedAt, "1970-01-01T00:00:00Z")
        XCTAssertEqual(report.session.endedAt, "1970-01-01T00:02:05Z")
        XCTAssertEqual(report.session.endedBy, .candidate)
        XCTAssertFalse(report.session.isRehearsal)
        XCTAssertEqual(report.session.secondsCovered, 1)
        XCTAssertFalse(engine.isSessionRunning)
        XCTAssertEqual(observation.timesStopped, 1)
        XCTAssertNil(engine.failure)
    }

    func testNothingBeginsWithoutAnInvitationExceptARehearsal() {
        engine.beginSession()
        XCTAssertEqual(engine.state, .noInvitation)
        XCTAssertEqual(observation.timesStarted, 0)
        engine.beginRehearsal()
        XCTAssertEqual(engine.state, .rehearsing(nil, startedAt: Self.start))
        XCTAssertEqual(observation.timesStarted, 1)
    }

    func testASessionEndsBySchedulePreciselyWhenItsMinutesHaveRunOutSinceItStarted() throws {
        try getReady(for: .example(minutes: 45))
        timeNow = Self.start.addingTimeInterval(131)
        engine.beginSession()

        timeNow = Self.start.addingTimeInterval(131 + 45 * 60 - 1)
        engine.endSessionIfItsMinutesHaveRunOut()
        XCTAssertTrue(engine.isSessionRunning, "one second is left")

        timeNow = Self.start.addingTimeInterval(131 + 45 * 60)
        engine.endSessionIfItsMinutesHaveRunOut()
        let report = try concludedSession().report
        XCTAssertEqual(report.session.endedBy, .schedule)
        XCTAssertEqual(report.session.startedAt, "1970-01-01T00:02:11Z")
        XCTAssertEqual(report.session.endedAt, "1970-01-01T00:47:11Z")
        XCTAssertEqual(observation.timesStopped, 1)
    }

    func testOnlyASessionThatEndsOnScheduleCallsTheCandidateBack() throws {
        var timesCalledBack = 0
        engine.whenASessionEndsOnSchedule = { timesCalledBack += 1 }
        try getReady(for: .example(minutes: 45))
        engine.beginSession()
        engine.endSession()
        XCTAssertEqual(timesCalledBack, 0, "the candidate ended it, and is looking")
        engine.leaveReport()

        try getReady(for: .example(minutes: 45))
        engine.beginSession()
        timeNow = Self.start.addingTimeInterval(45 * 60)
        engine.endSessionIfItsMinutesHaveRunOut()
        engine.endSessionIfItsMinutesHaveRunOut()
        XCTAssertEqual(timesCalledBack, 1)
    }

    func testARehearsalHasNoScheduleAndEndsOnlyWhenTheCandidateEndsIt() throws {
        try getReady(for: .example(minutes: 5))
        engine.beginRehearsal()
        timeNow = Self.start.addingTimeInterval(24 * 60 * 60)
        engine.endSessionIfItsMinutesHaveRunOut()
        XCTAssertEqual(engine.state, .rehearsing(.example(minutes: 5), startedAt: Self.start))
        engine.endSession()
        XCTAssertEqual(try concludedSession().report.session.endedBy, .candidate)
    }

    func testAConclusionTheCoreRefusesIsMadeAgainOnceTheOriginsItWantsAreLearned() throws {
        try getReady(for: .example())
        engine.beginSession()
        for _ in 0..<30 {
            _ = try session.observe(snapshotOfAWindowThatHidesFromCapture(), environment: .withNothingOutOfView())
        }
        XCTAssertEqual(try session.learn([:]).originsWanted, ["Helper"], "the core would refuse to conclude now")
        XCTAssertEqual(observation.appsWhoseOriginWasAsked, [])

        timeNow = Self.start.addingTimeInterval(30)
        engine.endSession()

        let report = try concludedSession().report
        XCTAssertEqual(observation.appsWhoseOriginWasAsked, ["Helper"])
        XCTAssertEqual(report.session.secondsCovered, 30, "learning an origin did not add a second, and nothing was lost")
        XCTAssertEqual(report.apps.map(\.name), ["Helper"])
        XCTAssertEqual(report.session.endedAt, "1970-01-01T00:00:30Z")
        XCTAssertNil(engine.failure)
    }

    func testTheReportFileIsNamedAfterTheTitleAndDateAndIsSealedAroundExactlyTheBytesTheCoreReturned() throws {
        try getReady(for: .example())
        engine.beginSession()
        _ = try session.observe(snapshotOfAWindowThatHidesFromCapture(), environment: .withNothingOutOfView())
        XCTAssertNil(engine.reportFile)
        engine.endSession()

        let concluded = try concludedSession()
        let file = try XCTUnwrap(engine.reportFile)
        XCTAssertEqual(file.lastPathComponent, "Senior engineer interview 1970-01-01.sapiens")
        XCTAssertEqual(file.deletingLastPathComponent().lastPathComponent, "Reports")
        let saved = try Data(contentsOf: file)
        XCTAssertNotEqual(saved, concluded.reportAsTheCoreWroteIt)
        let opened = try SealedReportOpening.open(saved, with: .example)
        XCTAssertEqual(opened, concluded.reportAsTheCoreWroteIt)
        let text = try XCTUnwrap(String(data: opened, encoding: .utf8))
        XCTAssertTrue(text.hasPrefix(#"{"version":3,"invitation":{"version":1,"id":"q3J8m0Yw2bq1sVfXkT9cUA","#),
                      "the fields are in the order the core writes them, not sorted again: \(text)")

        engine.leaveReport()
        XCTAssertEqual(engine.state, .noInvitation, "an invitation is used once")
        XCTAssertNil(engine.reportFile)
        XCTAssertEqual(try Data(contentsOf: file), saved, "the file stays")
    }

    func testASessionLeavesNoFileOnTheMacThatHoldsItsReportUnsealed() throws {
        try getReady(for: .example())
        engine.beginSession()
        _ = try session.observe(snapshotOfAWindowThatHidesFromCapture(), environment: .withNothingOutOfView())
        engine.endSession()

        let sealedFile = try XCTUnwrap(engine.reportFile).standardizedFileURL
        let everyFile = try XCTUnwrap(FileManager.default.enumerator(at: directory, includingPropertiesForKeys: [.isRegularFileKey]))
            .compactMap { $0 as? URL }
            .filter { try $0.resourceValues(forKeys: [.isRegularFileKey]).isRegularFile == true }
        XCTAssertEqual(everyFile.map(\.standardizedFileURL), [sealedFile])
        let saved = try Data(contentsOf: sealedFile)
        XCTAssertEqual(saved.prefix(7), Data("SAPIENS".utf8))
        for wordOfTheReport in ["Northwind", "Helper", "notCovered"] {
            XCTAssertNil(saved.range(of: Data(wordOfTheReport.utf8)), wordOfTheReport)
        }
    }

    func testTheReportOfARehearsalIsMarkedAsOneAndKeptApartFromTheReportsOfSessions() throws {
        engine.beginRehearsal()
        engine.endSession()
        let concluded = try concludedSession()
        XCTAssertTrue(concluded.report.session.isRehearsal)
        XCTAssertNil(concluded.report.invitation)
        let file = try XCTUnwrap(engine.reportFile)
        XCTAssertEqual(file.lastPathComponent, "Rehearsal 1970-01-01.sapiens.json")
        XCTAssertEqual(file.deletingLastPathComponent().lastPathComponent, "Rehearsals")
        XCTAssertEqual(try Data(contentsOf: file), concluded.reportAsTheCoreWroteIt)
        XCTAssertFalse(FileManager.default.fileExists(atPath: directory.appendingPathComponent("Reports").path))
    }

    func testAfterARehearsalUnderAnInvitationTheSessionCanStillBegin() throws {
        try getReady(for: .example())
        engine.beginRehearsal()
        XCTAssertEqual(engine.state, .rehearsing(.example(), startedAt: Self.start))
        engine.endSession()
        let report = try concludedSession().report
        XCTAssertTrue(report.session.isRehearsal)
        XCTAssertEqual(report.invitation, .example())
        let file = try XCTUnwrap(engine.reportFile)
        XCTAssertEqual(file.deletingLastPathComponent().lastPathComponent, "Rehearsals")
        XCTAssertEqual(file.lastPathComponent, "Senior engineer interview 1970-01-01.sapiens.json")
        XCTAssertEqual(try Data(contentsOf: file), try concludedSession().reportAsTheCoreWroteIt,
                       "a rehearsal is never sent, so it is never sealed, even under an invitation")

        engine.leaveReport()
        XCTAssertEqual(engine.state, .gettingReady(.example()))
        engine.beginSession()
        XCTAssertEqual(engine.state, .inSession(.example(), startedAt: Self.start))
    }

    func testObservationStartsAtTheLevelOfTheInvitationAndAtStandardWithNone() throws {
        try getReady(for: .example(level: .standard))
        engine.beginSession()
        XCTAssertEqual(observation.levelsStartedAt, [.standard])
        engine.endSession()
        engine.leaveReport()

        engine.beginRehearsal()
        XCTAssertEqual(observation.levelsStartedAt, [.standard, .standard], "a rehearsal with no invitation asks for the least")
        engine.endSession()
        engine.leaveReport()

        try getReady(for: .example(level: .full))
        engine.beginRehearsal()
        XCTAssertEqual(observation.levelsStartedAt, [.standard, .standard, .full],
                       "a rehearsal shows what the session under its invitation would")
        engine.endSession()
        engine.leaveReport()
        engine.beginSession()
        XCTAssertEqual(observation.levelsStartedAt, [.standard, .standard, .full, .full])
        engine.endSession()
        XCTAssertEqual(observation.timesStopped, 4)
    }

    func testASessionTheCoreCannotConcludeEndsWithoutAReportAndKeepsItsInvitation() throws {
        try getReady(for: .example())
        engine.beginSession()
        try concludeTheSessionBehindTheEnginesBack()
        engine.endSession()

        XCTAssertEqual(engine.state, .gettingReady(.example()))
        guard case .sessionEndedWithoutReport(let reason) = engine.failure else { return XCTFail("\(String(describing: engine.failure))") }
        XCTAssertTrue(reason.contains("no session was begun"), reason)
        XCTAssertEqual(observation.timesStopped, 1)
        XCTAssertNil(engine.reportFile)

        engine.beginSession()
        XCTAssertNil(engine.failure)
        XCTAssertTrue(engine.isSessionRunning)
    }

    func testARehearsalTheCoreCannotConcludeSaysItWasARehearsalWhereverItLands() throws {
        try getReady(for: .example())
        engine.beginRehearsal()
        try concludeTheSessionBehindTheEnginesBack()
        engine.endSession()
        XCTAssertEqual(engine.state, .gettingReady(.example()))
        guard case .rehearsalEndedWithoutReport = engine.failure else { return XCTFail("\(String(describing: engine.failure))") }

        engine.decline()
        engine.beginRehearsal()
        try concludeTheSessionBehindTheEnginesBack()
        engine.endSession()
        XCTAssertEqual(engine.state, .noInvitation)
        guard case .rehearsalEndedWithoutReport = engine.failure else { return XCTFail("\(String(describing: engine.failure))") }
    }

    func testANewLinkPutsAwayTheFailureOfTheSessionBefore() throws {
        try getReady(for: .example())
        engine.beginSession()
        try concludeTheSessionBehindTheEnginesBack()
        engine.endSession()
        XCTAssertNotNil(engine.failure)
        try receive(.example(title: "Another interview"))
        XCTAssertNil(engine.failure)
    }

    func testAReportThatCannotBeSavedIsStillHeldAndTheFailureIsSaid() throws {
        let fileWhereTheFolderShouldBe = directory.appendingPathComponent("occupied")
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        try Data().write(to: fileWhereTheFolderShouldBe)
        engine = makeEngine(savingReportsIn: fileWhereTheFolderShouldBe)

        try getReady(for: .example())
        engine.beginSession()
        engine.endSession()

        XCTAssertFalse(try concludedSession().reportAsTheCoreWroteIt.isEmpty)
        XCTAssertNil(engine.reportFile)
        guard case .reportNotSaved = engine.failure else { return XCTFail("\(String(describing: engine.failure))") }
    }

    func testAgreeingGetsReadyGoingBackShowsTheInvitationAgainAndDecliningLeavesIt() throws {
        try receive(.example())
        engine.agree()
        XCTAssertEqual(engine.state, .gettingReady(.example()))
        engine.backToInvitation()
        XCTAssertEqual(engine.state, .invited(.example()))
        engine.agree()
        engine.decline()
        XCTAssertEqual(engine.state, .noInvitation)
        XCTAssertEqual(observation.timesStarted, 0, "none of it observes anything")
    }

    func testASessionCannotBeginBeforeTheCandidateAgrees() throws {
        try receive(.example())
        engine.beginSession()
        XCTAssertEqual(engine.state, .invited(.example()))
        XCTAssertEqual(observation.timesStarted, 0)
    }

    func testAQuestionIsAskedBeforeBeginningASessionLongBeforeItsScheduleByTheEnginesOwnClock() throws {
        let scheduledStart = try XCTUnwrap(Invitation.example().startsAtDate)
        XCTAssertNil(engine.questionBeforeBeginningASession(networkObserver: .on), "there is no invitation to begin under")
        try getReady(for: .example())

        timeNow = scheduledStart.addingTimeInterval(-2 * 60 * 60)
        XCTAssertEqual(engine.questionBeforeBeginningASession(networkObserver: .on),
                       SessionStartQuestion.before(SessionStartWording(invitation: .example(), now: timeNow), networkObserver: .on))
        XCTAssertNotNil(engine.questionBeforeBeginningASession(networkObserver: .on))

        timeNow = scheduledStart
        XCTAssertNil(engine.questionBeforeBeginningASession(networkObserver: .on))
    }

    func testTheMomentTheMinutesRunOutIsWhatEndsTheSession() throws {
        XCTAssertNil(engine.momentTheMinutesRunOut)
        try getReady(for: .example(minutes: 45))
        timeNow = Self.start.addingTimeInterval(60)
        engine.beginSession()
        let moment = try XCTUnwrap(engine.momentTheMinutesRunOut)
        XCTAssertEqual(moment, Self.start.addingTimeInterval(60 + 45 * 60))
        timeNow = moment
        engine.endSessionIfItsMinutesHaveRunOut()
        XCTAssertEqual(try concludedSession().report.session.endedBy, .schedule)
        XCTAssertNil(engine.momentTheMinutesRunOut)
    }

    func testARehearsalRemembersWhenItStarted() {
        timeNow = Self.start.addingTimeInterval(42)
        engine.beginRehearsal()
        XCTAssertEqual(engine.state, .rehearsing(nil, startedAt: Self.start.addingTimeInterval(42)))
    }

    func testAFailureCanBeDismissed() throws {
        try getReady(for: .example())
        engine.beginSession()
        try concludeTheSessionBehindTheEnginesBack()
        engine.endSession()
        XCTAssertNotNil(engine.failure)
        engine.dismissFailure()
        XCTAssertNil(engine.failure)
        XCTAssertEqual(engine.state, .gettingReady(.example()))
    }

    func testAReportThatCouldNotBeSavedCanBeSavedAgainOrElsewhere() throws {
        let fileWhereTheFolderShouldBe = directory.appendingPathComponent("occupied")
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        try Data().write(to: fileWhereTheFolderShouldBe)
        engine = makeEngine(savingReportsIn: fileWhereTheFolderShouldBe)
        try getReady(for: .example())
        engine.beginSession()
        engine.endSession()
        guard case .reportNotSaved = engine.failure else { return XCTFail("\(String(describing: engine.failure))") }
        XCTAssertEqual(engine.nameOfTheReportFile, "Senior engineer interview 1970-01-01.sapiens", "the name to suggest elsewhere")

        try FileManager.default.removeItem(at: fileWhereTheFolderShouldBe)
        engine.saveReportAgain()
        XCTAssertNil(engine.failure)
        let savedAgain = try Data(contentsOf: try XCTUnwrap(engine.reportFile))
        XCTAssertEqual(try SealedReportOpening.open(savedAgain, with: .example), try concludedSession().reportAsTheCoreWroteIt)

        let elsewhere = directory.appendingPathComponent("A copy.sapiens")
        engine.saveReport(to: elsewhere)
        XCTAssertEqual(engine.reportFile, elsewhere)
        XCTAssertEqual(try Data(contentsOf: elsewhere), savedAgain, "the report is sealed once, and every copy is that one")
    }

    func testAReportWhoseFileWasDeletedIsSavedAgainFromTheSameSealedBytesBeforeItIsSent() throws {
        try getReady(for: .example())
        engine.beginSession()
        engine.endSession()
        let file = try XCTUnwrap(engine.reportFile)
        let sealedOnce = try Data(contentsOf: file)
        XCTAssertEqual(engine.reportFileSavedAgainIfItIsGone(), file, "a file that is where it was is the one to send")

        try FileManager.default.removeItem(at: file)
        XCTAssertEqual(engine.reportFileSavedAgainIfItIsGone(), file)
        XCTAssertEqual(try Data(contentsOf: file), sealedOnce, "the report is sealed once, and the file saved again is that one")
        XCTAssertNil(engine.failure)
    }

    func testAReportThatCannotBeSavedAgainIsNotSentAndTheScreenSaysItWasNotSaved() throws {
        try getReady(for: .example())
        engine.beginSession()
        engine.endSession()
        let folder = try XCTUnwrap(engine.reportFile).deletingLastPathComponent()
        try FileManager.default.removeItem(at: folder)
        try Data().write(to: folder)
        XCTAssertNil(engine.reportFileSavedAgainIfItIsGone())
        guard case .reportNotSaved = engine.failure else { return XCTFail("\(String(describing: engine.failure))") }
    }

    func testThereIsNoReportFileToSendBeforeASessionHasEnded() throws {
        XCTAssertNil(engine.reportFileSavedAgainIfItIsGone())
        try getReady(for: .example())
        engine.beginSession()
        XCTAssertNil(engine.reportFileSavedAgainIfItIsGone())
    }

    func testARehearsalThatCouldNotBeSavedIsSavedElsewhereAsTheCoreWroteIt() throws {
        let fileWhereTheFolderShouldBe = directory.appendingPathComponent("occupied")
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        try Data().write(to: fileWhereTheFolderShouldBe)
        engine = makeEngine(savingReportsIn: fileWhereTheFolderShouldBe)
        engine.beginRehearsal()
        engine.endSession()
        guard case .reportNotSaved = engine.failure else { return XCTFail("\(String(describing: engine.failure))") }
        XCTAssertEqual(engine.nameOfTheReportFile, "Rehearsal 1970-01-01.sapiens.json")

        let elsewhere = directory.appendingPathComponent("A copy.sapiens.json")
        engine.saveReport(to: elsewhere)
        XCTAssertEqual(try Data(contentsOf: elsewhere), try concludedSession().reportAsTheCoreWroteIt)
    }
}
