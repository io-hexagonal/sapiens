// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class MoveToApplicationsTests: XCTestCase {
    private var apps: TemporaryApps!
    private var downloads: URL!
    private var applications: URL!
    private var reopened: [URL] = []
    private var quits = 0
    private var reopens = true

    override func setUpWithError() throws {
        apps = try TemporaryApps()
        downloads = try apps.folder("Downloads")
        applications = try apps.folder("Applications")
        reopened = []
        quits = 0
        reopens = true
    }

    override func tearDown() {
        apps.remove()
    }

    private func move(_ app: URL) -> MoveToApplications {
        MoveToApplications(copy: ApplicationsFolderCopy(applicationsFolder: applications), app: app, name: "Sapiens",
                           reopen: { [unowned self] in
                               reopened.append($0)
                               return reopens
                           },
                           quit: { [unowned self] in quits += 1 }, inTheBackground: { $0() }, backOnTheMainQueue: { $0() })
    }

    func testWithNoOtherCopyItMovesReopensFromTheApplicationsFolderAndQuits() throws {
        let moving = move(try apps.app(named: "Sapiens", in: downloads, build: "5"))
        moving.start()
        XCTAssertEqual(reopened.map(\.lastPathComponent), ["Sapiens.app"])
        XCTAssertEqual(reopened.first?.deletingLastPathComponent().standardizedFileURL, applications.standardizedFileURL)
        XCTAssertEqual(quits, 1)
    }

    func testAnOlderCopyIsReplacedOnlyOnceTheCandidateConfirms() throws {
        try apps.app(named: "Sapiens", in: applications, build: "4")
        let moving = move(try apps.app(named: "Sapiens", in: downloads, build: "5"))
        moving.start()
        guard case .confirmingReplacement(let replacement) = moving.progress else { return XCTFail("\(moving.progress)") }
        XCTAssertEqual(replacement.versionInApplications.build, "4")
        XCTAssertEqual(replacement.versionOfThisCopy.build, "5")
        XCTAssertEqual(ApplicationsFolderCopy.version(of: applications.appendingPathComponent("Sapiens.app")).build, "4")
        XCTAssertEqual(quits, 0)
        moving.replaceTheOtherCopy()
        XCTAssertEqual(ApplicationsFolderCopy.version(of: applications.appendingPathComponent("Sapiens.app")).build, "5")
        XCTAssertEqual(quits, 1)
    }

    func testKeepingTheOtherCopyLeavesItAndGoesBack() throws {
        try apps.app(named: "Sapiens", in: applications, build: "4")
        let moving = move(try apps.app(named: "Sapiens", in: downloads, build: "5"))
        moving.start()
        moving.keepTheOtherCopy()
        XCTAssertEqual(moving.progress, .notStarted)
        XCTAssertEqual(ApplicationsFolderCopy.version(of: applications.appendingPathComponent("Sapiens.app")).build, "4")
        XCTAssertEqual(reopened, [])
    }

    func testACopyThatFailsSaysSoAndNeitherReopensNorQuits() throws {
        let moving = move(try apps.app(named: "Sapiens", in: downloads, build: "5"))
        try FileManager.default.setAttributes([.posixPermissions: 0o555], ofItemAtPath: applications.path)
        moving.start()
        guard case .failed(.notPermitted) = moving.progress else { return XCTFail("\(moving.progress)") }
        XCTAssertEqual(reopened, [])
        XCTAssertEqual(quits, 0)
    }

    func testACopyThatCannotBeReopenedStaysOpenAndSaysSo() throws {
        reopens = false
        let moving = move(try apps.app(named: "Sapiens", in: downloads, build: "5"))
        moving.start()
        XCTAssertEqual(moving.progress, .movedButNotReopened)
        XCTAssertEqual(quits, 0)
    }

    func testAnAppAlreadyInTheApplicationsFolderDoesNothing() throws {
        let moving = move(try apps.app(named: "Sapiens", in: applications, build: "5"))
        moving.start()
        XCTAssertEqual(moving.progress, .notStarted)
        XCTAssertEqual(reopened, [])
    }
}
