// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class ApplicationsFolderCopyTests: XCTestCase {
    private var apps: TemporaryApps!
    private var downloads: URL!
    private var applications: URL!

    override func setUpWithError() throws {
        apps = try TemporaryApps()
        downloads = try apps.folder("Downloads")
        applications = try apps.folder("Applications")
    }

    override func tearDown() {
        apps.remove()
    }

    private var copy: ApplicationsFolderCopy {
        ApplicationsFolderCopy(applicationsFolder: applications)
    }

    func testTheDestinationIsTheAppsNameInTheApplicationsFolder() throws {
        let app = try apps.app(named: "Sapiens 2", in: downloads, build: "5")
        let plan = try XCTUnwrap(copy.plan(for: app, named: "Sapiens"))
        XCTAssertEqual(plan.destination.lastPathComponent, "Sapiens.app")
        XCTAssertEqual(plan.destination.deletingLastPathComponent().standardizedFileURL, applications.standardizedFileURL)
        XCTAssertEqual(plan.sourceVersion, ApplicationsFolderCopy.Version(short: "0.1", build: "5"))
    }

    func testAnAppAlreadyInTheApplicationsFolderHasNothingToMove() throws {
        let app = try apps.app(named: "Sapiens", in: applications, build: "5")
        XCTAssertNil(copy.plan(for: app, named: "Sapiens"))
    }

    func testNothingIsReplacedWhenTheApplicationsFolderHasNoSapiens() throws {
        let app = try apps.app(named: "Sapiens", in: downloads, build: "5")
        let plan = try XCTUnwrap(copy.plan(for: app, named: "Sapiens"))
        XCTAssertFalse(plan.replacesAnotherCopy)
        XCTAssertNil(plan.replacedVersion)
    }

    func testAnOlderSapiensInTheApplicationsFolderIsReplacedAndNamedByItsVersion() throws {
        try apps.app(named: "Sapiens", in: applications, build: "4")
        let app = try apps.app(named: "Sapiens", in: downloads, build: "5")
        let plan = try XCTUnwrap(copy.plan(for: app, named: "Sapiens"))
        XCTAssertTrue(plan.replacesAnotherCopy)
        XCTAssertEqual(plan.replacedVersion, ApplicationsFolderCopy.Version(short: "0.1", build: "4"))
    }

    func testCopyingPutsTheAppInTheApplicationsFolderAndLeavesNothingElse() throws {
        let app = try apps.app(named: "Sapiens", in: downloads, build: "5")
        let plan = try XCTUnwrap(copy.plan(for: app, named: "Sapiens"))
        try copy.copy(plan)
        XCTAssertEqual(ApplicationsFolderCopy.version(of: plan.destination).build, "5")
        XCTAssertEqual(try FileManager.default.contentsOfDirectory(atPath: applications.path), ["Sapiens.app"])
        XCTAssertTrue(FileManager.default.fileExists(atPath: app.path))
    }

    func testCopyingReplacesTheOlderSapiens() throws {
        try apps.app(named: "Sapiens", in: applications, build: "4")
        let app = try apps.app(named: "Sapiens", in: downloads, build: "5")
        try copy.copy(try XCTUnwrap(copy.plan(for: app, named: "Sapiens")))
        XCTAssertEqual(ApplicationsFolderCopy.version(of: applications.appendingPathComponent("Sapiens.app")).build, "5")
        XCTAssertEqual(try FileManager.default.contentsOfDirectory(atPath: applications.path), ["Sapiens.app"])
    }

    func testAnApplicationsFolderThatRefusesWritingIsAPermissionNotGranted() throws {
        let app = try apps.app(named: "Sapiens", in: downloads, build: "5")
        let plan = try XCTUnwrap(copy.plan(for: app, named: "Sapiens"))
        try FileManager.default.setAttributes([.posixPermissions: 0o555], ofItemAtPath: applications.path)
        XCTAssertThrowsError(try copy.copy(plan)) { error in
            guard case .notPermitted = error as? ApplicationsFolderCopy.Failure else { return XCTFail("\(error)") }
        }
    }

    func testAnAppThatIsGoneCannotBeCopied() throws {
        let app = try apps.app(named: "Sapiens", in: downloads, build: "5")
        let plan = try XCTUnwrap(copy.plan(for: app, named: "Sapiens"))
        try FileManager.default.removeItem(at: app)
        XCTAssertThrowsError(try copy.copy(plan)) { error in
            guard case .notCopied = error as? ApplicationsFolderCopy.Failure else { return XCTFail("\(error)") }
        }
        XCTAssertEqual(try FileManager.default.contentsOfDirectory(atPath: applications.path), [])
    }
}
