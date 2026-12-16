// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class RemovalTests: XCTestCase {
    private final class MacThatRecordsWhatIsRemoved: RemovalSteps {
        var failureOfTheNetworkObserver: String?
        var failureOfTheApp: String?
        var answersAboutTheNetworkObserver = true
        private(set) var answerAboutTheNetworkObserverStillWaiting: ((_ failure: String?) -> Void)?
        private(set) var whatWasAsked: [String] = []
        private let applicationSupportFolder: URL

        init(applicationSupportFolder: URL) {
            self.applicationSupportFolder = applicationSupportFolder
        }

        func removeTheNetworkObserver(then whenDone: @escaping (_ failure: String?) -> Void) {
            whatWasAsked.append("network observer")
            guard answersAboutTheNetworkObserver else { return answerAboutTheNetworkObserverStillWaiting = whenDone }
            whenDone(failureOfTheNetworkObserver)
        }

        func moveTheAppToTheBin(then whenDone: @escaping (_ failure: String?) -> Void) {
            let folderIsGone = !FileManager.default.fileExists(atPath: applicationSupportFolder.path)
            whatWasAsked.append(folderIsGone ? "app, after the folder" : "app, before the folder")
            whenDone(failureOfTheApp)
        }

        func quit() {
            whatWasAsked.append("quit")
        }
    }

    private var directory: URL!
    private var applicationSupportFolder: URL!
    private var reports: ReportFiles!
    private var networkObserver = NetworkObserverState.on
    private var mac: MacThatRecordsWhatIsRemoved!
    private var removal: Removal!
    private var whatWaitsForTheTimeToRunOut: [(seconds: TimeInterval, work: () -> Void)] = []

    override func setUpWithError() throws {
        directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        applicationSupportFolder = directory.appendingPathComponent("Sapiens", isDirectory: true)
        reports = ReportFiles(folder: applicationSupportFolder)
        mac = MacThatRecordsWhatIsRemoved(applicationSupportFolder: applicationSupportFolder)
        whatWaitsForTheTimeToRunOut = []
        removal = Removal(applicationSupportFolder: applicationSupportFolder, networkObserver: { [unowned self] in networkObserver },
                          mac: mac, afterSeconds: { [unowned self] seconds, work in whatWaitsForTheTimeToRunOut.append((seconds, work)) })
    }

    override func tearDownWithError() throws {
        try? FileManager.default.removeItem(at: directory)
    }

    func testAskingSaysWhetherThereAreReportsAndANetworkObserverToRemove() throws {
        networkObserver = .notSetUp
        removal.ask()
        XCTAssertTrue(removal.isAsked)
        XCTAssertEqual(removal.progress, Removal.Progress(hasReports: false, hasTheNetworkObserver: false))

        _ = try reports.write(Data("{}".utf8), for: .example())
        networkObserver = .awaitingApproval
        removal.ask()
        XCTAssertEqual(removal.progress, Removal.Progress(hasReports: true, hasTheNetworkObserver: true))
    }

    func testACopyIsKeptBeforeEverythingElseGoes() throws {
        let report = try reports.write(Data("report".utf8), for: .example())
        removal.ask()
        let copy = directory.appendingPathComponent("Sapiens reports", isDirectory: true)
        removal.keepACopy(to: copy)
        XCTAssertEqual(removal.progress.copy, .kept)

        removal.removeEverything()
        XCTAssertFalse(FileManager.default.fileExists(atPath: applicationSupportFolder.path))
        XCTAssertEqual(try Data(contentsOf: copy.appendingPathComponent("Reports/\(report.lastPathComponent)")), Data("report".utf8))
    }

    func testACopyThatCouldNotBeMadeSaysWhy() throws {
        _ = try reports.write(Data("report".utf8), for: .example())
        let fileWhereTheCopyShouldGo = directory.appendingPathComponent("occupied/Sapiens reports")
        try Data().write(to: directory.appendingPathComponent("occupied"))
        removal.keepACopy(to: fileWhereTheCopyShouldGo)
        guard case .notMade = removal.progress.copy else { return XCTFail("\(removal.progress.copy)") }
    }

    func testTheNetworkObserverGoesFirstThenTheFolderThenTheAppAndSapiensQuits() throws {
        _ = try reports.write(Data("{}".utf8), for: .example())
        removal.ask()
        removal.removeEverything()
        XCTAssertEqual(mac.whatWasAsked, ["network observer", "app, after the folder", "quit"])
        XCTAssertFalse(removal.progress.isUnderway)
    }

    func testANetworkObserverThatIsNotThereIsNotAskedToBeRemoved() {
        networkObserver = .cannotBeSetUp(.notPermittedOnThisMac(domain: "OSSystemExtensionErrorDomain", code: 8))
        removal.ask()
        removal.removeEverything()
        XCTAssertEqual(mac.whatWasAsked, ["app, after the folder", "quit"])
    }

    func testACopyOutsideApplicationsSaysTheNetworkObserverStaysAndWhereItIsRemoved() {
        for obstacle in [NetworkObserverObstacle.notInApplications, .inAReadOnlyPlace] {
            networkObserver = .cannotBeSetUp(obstacle)
            removal.ask()
            let row = RemovalChecklist.rows(of: removal.progress).first { $0.subject == "Network observer" }
            XCTAssertEqual(row?.reason, RemovalChecklist.whereTheNetworkObserverIsRemoved, "\(obstacle)")
            XCTAssertEqual(row?.state, .said("Stays"), "\(obstacle)")
            XCTAssertFalse(removal.progress.hasTheNetworkObserver, "\(obstacle)")
        }
        networkObserver = .on
        removal.ask()
        XCTAssertFalse(removal.progress.isTheNetworkObserverOutOfReach)
    }

    func testANetworkObserverWhoseSettingUpFailedForAReasonNotKnownIsStillAskedToBeRemoved() {
        networkObserver = .cannotBeSetUp(.unexpected(domain: "NEFilterErrorDomain", code: 6))
        removal.ask()
        removal.removeEverything()
        XCTAssertEqual(mac.whatWasAsked, ["network observer", "app, after the folder", "quit"],
                       "the extension may be installed although the filter could not be set up")
    }

    func testANetworkObserverThatCouldNotBeTakenOffLeavesTheReportsAndTheAppSoRemovingCanBeTriedAgain() throws {
        let report = try reports.write(Data("report".utf8), for: .example())
        mac.failureOfTheNetworkObserver = "refused"
        removal.ask()
        removal.removeEverything()
        XCTAssertEqual(removal.progress.whatStayed, [.networkObserver(reason: "refused")])
        XCTAssertEqual(mac.whatWasAsked, ["network observer"], "neither the Bin nor quitting was asked for")
        XCTAssertEqual(try Data(contentsOf: report), Data("report".utf8), "the reports are still there")
        XCTAssertFalse(removal.progress.isUnderway)
        XCTAssertTrue(removal.progress.canBeTriedAgain)
        XCTAssertEqual(RemovalChecklist.rows(of: removal.progress).map(\.subject),
                       ["Network observer", "Accessibility", "Screen & System Audio Recording"])
        XCTAssertTrue(RemovalChecklist.rows(of: removal.progress)[0].reason.hasSuffix(RemovalChecklist.whatWaitsForTheNetworkObserver))
        XCTAssertEqual(RemovalChecklist.details(of: removal.progress), ["refused"])

        mac.failureOfTheNetworkObserver = nil
        removal.removeEverything()
        XCTAssertEqual(mac.whatWasAsked, ["network observer", "network observer", "app, after the folder", "quit"])
        XCTAssertEqual(removal.progress.whatStayed, [])
    }

    func testAnAppThatCouldNotBeMovedToTheBinStaysOnScreenAndSapiensDoesNotQuit() {
        mac.failureOfTheApp = "in use"
        removal.ask()
        removal.removeEverything()
        XCTAssertEqual(removal.progress.whatStayed, [.app(reason: "in use")])
        XCTAssertFalse(mac.whatWasAsked.contains("quit"))
        XCTAssertFalse(removal.progress.canBeTriedAgain, "everything else is gone, so what is left is to drag the app to the Bin")
        XCTAssertEqual(RemovalChecklist.rows(of: removal.progress).map(\.subject), ["Sapiens", "Accessibility", "Screen & System Audio Recording"])
    }

    func testAFolderThatCouldNotBeDeletedLeavesTheAppSoRemovingCanBeTriedAgain() throws {
        networkObserver = .notSetUp
        let report = try reports.write(Data("report".utf8), for: .example())
        let folderOfReports = report.deletingLastPathComponent()
        try FileManager.default.setAttributes([.posixPermissions: 0o500], ofItemAtPath: folderOfReports.path)
        defer { try? FileManager.default.setAttributes([.posixPermissions: 0o700], ofItemAtPath: folderOfReports.path) }
        removal.ask()
        removal.removeEverything()
        guard removal.progress.whatStayed.count == 1, case .applicationSupportFolder = removal.progress.whatStayed[0] else {
            return XCTFail("\(removal.progress.whatStayed)")
        }
        XCTAssertEqual(mac.whatWasAsked, [], "the app is not moved to the Bin while its folder is still there")
        XCTAssertTrue(removal.progress.canBeTriedAgain)
    }

    func testWhenMacOSNeverAnswersAboutTheNetworkObserverRemovingStopsAndALateAnswerChangesNothing() throws {
        let report = try reports.write(Data("report".utf8), for: .example())
        mac.answersAboutTheNetworkObserver = false
        removal.ask()
        removal.removeEverything()
        XCTAssertTrue(removal.progress.isUnderway)
        removal.removeEverything()
        XCTAssertEqual(mac.whatWasAsked, ["network observer"], "removing is not started twice while it is underway")

        XCTAssertEqual(whatWaitsForTheTimeToRunOut.map(\.seconds), [Removal.longestSecondsToWaitForMacOSToTakeTheNetworkObserverOff])
        whatWaitsForTheTimeToRunOut[0].work()
        XCTAssertFalse(removal.progress.isUnderway, "the screen can be used again")
        XCTAssertEqual(removal.progress.whatStayed, [.networkObserver(reason: Removal.macOSDidNotAnswer)])

        mac.answerAboutTheNetworkObserverStillWaiting?(nil)
        XCTAssertEqual(mac.whatWasAsked, ["network observer"])
        XCTAssertEqual(try Data(contentsOf: report), Data("report".utf8))
    }

    func testAnAnswerInTimeIsNotOverruledWhenTheTimeRunsOut() {
        removal.ask()
        removal.removeEverything()
        XCTAssertEqual(mac.whatWasAsked, ["network observer", "app, after the folder", "quit"])
        whatWaitsForTheTimeToRunOut.forEach { $0.work() }
        XCTAssertEqual(removal.progress.whatStayed, [])
    }
}
