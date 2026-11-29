// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class RemovalTests: XCTestCase {
    private final class MacThatRecordsWhatIsRemoved: RemovingFromTheMac {
        var failureOfTheNetworkObserver: String?
        var failureOfTheApp: String?
        private(set) var whatWasAsked: [String] = []
        private let applicationSupportFolder: URL

        init(applicationSupportFolder: URL) {
            self.applicationSupportFolder = applicationSupportFolder
        }

        func removeTheNetworkObserver(then whenDone: @escaping (_ failure: String?) -> Void) {
            whatWasAsked.append("network observer")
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

    override func setUpWithError() throws {
        directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        applicationSupportFolder = directory.appendingPathComponent("Sapiens", isDirectory: true)
        reports = ReportFiles(folder: applicationSupportFolder)
        mac = MacThatRecordsWhatIsRemoved(applicationSupportFolder: applicationSupportFolder)
        removal = Removal(reports: reports, applicationSupportFolder: applicationSupportFolder, networkObserver: { [unowned self] in networkObserver },
                          mac: mac)
    }

    override func tearDownWithError() throws {
        try? FileManager.default.removeItem(at: directory)
    }

    func testAskingSaysWhetherThereAreReportsAndANetworkObserverToRemove() throws {
        networkObserver = .notSetUp
        removal.ask()
        XCTAssertTrue(removal.isAsked)
        XCTAssertEqual(removal.progress, Removal.Progress(hasReports: false, hasTheNetworkObserver: false))

        _ = try reports.write(Data("{}".utf8), title: "Interview", date: "2026-12-04", isRehearsal: false)
        networkObserver = .awaitingApproval
        removal.ask()
        XCTAssertEqual(removal.progress, Removal.Progress(hasReports: true, hasTheNetworkObserver: true))
    }

    func testACopyIsKeptBeforeEverythingElseGoes() throws {
        let report = try reports.write(Data("report".utf8), title: "Interview", date: "2026-12-04", isRehearsal: false)
        removal.ask()
        let copy = directory.appendingPathComponent("Sapiens reports", isDirectory: true)
        removal.keepACopy(to: copy)
        XCTAssertEqual(removal.progress.copy, .kept)

        removal.removeEverything()
        XCTAssertFalse(FileManager.default.fileExists(atPath: applicationSupportFolder.path))
        XCTAssertEqual(try Data(contentsOf: copy.appendingPathComponent("Reports/\(report.lastPathComponent)")), Data("report".utf8))
    }

    func testACopyThatCouldNotBeMadeSaysWhy() throws {
        _ = try reports.write(Data("report".utf8), title: "Interview", date: "2026-12-04", isRehearsal: false)
        let fileWhereTheCopyShouldGo = directory.appendingPathComponent("occupied/Sapiens reports")
        try Data().write(to: directory.appendingPathComponent("occupied"))
        removal.keepACopy(to: fileWhereTheCopyShouldGo)
        guard case .notMade = removal.progress.copy else { return XCTFail("\(removal.progress.copy)") }
    }

    func testTheNetworkObserverGoesFirstThenTheFolderThenTheAppAndSapiensQuits() throws {
        _ = try reports.write(Data("{}".utf8), title: "Interview", date: "2026-12-04", isRehearsal: false)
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

    func testWhatCouldNotBeRemovedStaysOnScreenAndSapiensDoesNotQuit() {
        mac.failureOfTheNetworkObserver = "refused"
        mac.failureOfTheApp = "in use"
        removal.ask()
        removal.removeEverything()
        XCTAssertEqual(removal.progress.whatStayed, [.networkObserver(reason: "refused"), .app(reason: "in use")])
        XCTAssertFalse(mac.whatWasAsked.contains("quit"))
        XCTAssertEqual(RemovalChecklist.rows(of: removal.progress).map(\.subject),
                       ["Network observer", "Sapiens", "Accessibility", "Screen & System Audio Recording"])
        XCTAssertEqual(RemovalChecklist.details(of: removal.progress), ["refused", "in use"])
    }
}
