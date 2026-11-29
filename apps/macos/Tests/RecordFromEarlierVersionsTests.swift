// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class RecordFromEarlierVersionsTests: XCTestCase {
    private var folder: URL!

    override func setUpWithError() throws {
        folder = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
    }

    override func tearDownWithError() throws {
        try? FileManager.default.removeItem(at: folder)
    }

    private func file(_ name: String) -> URL {
        folder.appendingPathComponent(name, isDirectory: false)
    }

    func testTheRecordAnEarlierVersionKeptIsDeletedAndTheReportsAndTheHeldInvitationStay() throws {
        for name in ["store.json", "Held invitation.json"] { try Data("{}".utf8).write(to: file(name)) }
        let reports = folder.appendingPathComponent("Reports", isDirectory: true)
        try FileManager.default.createDirectory(at: reports, withIntermediateDirectories: true)

        RecordFromEarlierVersions(folder: folder).delete()

        XCTAssertFalse(FileManager.default.fileExists(atPath: file("store.json").path))
        XCTAssertTrue(FileManager.default.fileExists(atPath: file("Held invitation.json").path))
        XCTAssertTrue(FileManager.default.fileExists(atPath: reports.path))
    }

    func testDeletingWhenNoRecordWasLeftDoesNothing() {
        RecordFromEarlierVersions(folder: folder).delete()

        XCTAssertTrue(FileManager.default.fileExists(atPath: folder.path))
    }
}
