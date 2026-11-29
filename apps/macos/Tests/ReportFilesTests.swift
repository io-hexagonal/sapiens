// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class ReportFilesTests: XCTestCase {
    private var directory: URL!
    private var reports: ReportFiles!

    override func setUpWithError() throws {
        directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        reports = ReportFiles(directory: directory)
    }

    override func tearDownWithError() throws {
        try? FileManager.default.removeItem(at: directory)
    }

    func testAReportIsWrittenByteForByteToAFileNamedAfterItsTitleAndDate() throws {
        let report = Data("{\"version\":1,  \"apps\":[]}\n".utf8)
        let file = try reports.write(report, title: "Senior engineer interview", date: "2026-12-04", isRehearsal: false)
        XCTAssertEqual(file.lastPathComponent, "Senior engineer interview 2026-12-04.sapiens")
        XCTAssertEqual(file.deletingLastPathComponent().standardizedFileURL,
                       directory.appendingPathComponent("Reports", isDirectory: true).standardizedFileURL)
        XCTAssertEqual(try Data(contentsOf: file), report)
    }

    func testTheReportOfARehearsalIsKeptApartFromTheReportsOfSessions() throws {
        let ofTheSession = try reports.write(Data("session".utf8), title: "Interview", date: "2026-12-04", isRehearsal: false)
        let ofTheRehearsal = try reports.write(Data("rehearsal".utf8), title: "Interview", date: "2026-12-04", isRehearsal: true)
        XCTAssertEqual(ofTheRehearsal.deletingLastPathComponent().lastPathComponent, "Rehearsals")
        XCTAssertEqual(ofTheSession.lastPathComponent, "Interview 2026-12-04.sapiens", "sealed, so not named as JSON")
        XCTAssertEqual(ofTheRehearsal.lastPathComponent, "Interview 2026-12-04.sapiens.json", "plain, as the core wrote it")
        XCTAssertEqual(try Data(contentsOf: ofTheSession), Data("session".utf8), "the rehearsal did not replace it")
        XCTAssertEqual(try FileManager.default.contentsOfDirectory(atPath: ofTheSession.deletingLastPathComponent().path),
                       [ofTheSession.lastPathComponent])
    }

    func testALaterReportWithTheSameTitleAndDateReplacesTheEarlierOne() throws {
        _ = try reports.write(Data("earlier".utf8), title: "Interview", date: "2026-12-04", isRehearsal: false)
        let file = try reports.write(Data("later".utf8), title: "Interview", date: "2026-12-04", isRehearsal: false)
        XCTAssertEqual(try Data(contentsOf: file), Data("later".utf8))
    }

    func testWhatAFileNameCannotHoldIsReplacedInTheTitle() throws {
        XCTAssertEqual(ReportFiles.fileName(title: "Front/back end: round 2\n", date: "2026-12-04", isRehearsal: false),
                       "Front-back end- round 2- 2026-12-04.sapiens")
        XCTAssertEqual(ReportFiles.fileName(title: "Front/back end: round 2\n", date: "2026-12-04", isRehearsal: true),
                       "Front-back end- round 2- 2026-12-04.sapiens.json")
        let file = try reports.write(Data("{}".utf8), title: "../../outside", date: "2026-12-04", isRehearsal: false)
        XCTAssertEqual(file.deletingLastPathComponent().lastPathComponent, "Reports")
        XCTAssertEqual(file.lastPathComponent, "..-..-outside 2026-12-04.sapiens")
    }

    func testATitleTooLongForAFileNameIsCutBetweenCharactersAndKeepsItsDateAndEnding() throws {
        let longestTitleAnInvitationAllows = String(repeating: "👩‍💻", count: 120)
        let name = ReportFiles.fileName(title: longestTitleAnInvitationAllows, date: "2026-12-04", isRehearsal: true)
        XCTAssertLessThanOrEqual(name.utf8.count, 255)
        XCTAssertTrue(name.hasSuffix(" 2026-12-04.sapiens.json"), name)
        XCTAssertEqual(name.count, 21 + " 2026-12-04.sapiens.json".count, "whole characters, as many as fit")
        let nameOfASealedReport = ReportFiles.fileName(title: longestTitleAnInvitationAllows, date: "2026-12-04", isRehearsal: false)
        XCTAssertLessThanOrEqual(nameOfASealedReport.utf8.count, 255)
        XCTAssertTrue(nameOfASealedReport.hasSuffix(" 2026-12-04.sapiens"), nameOfASealedReport)
        XCTAssertNoThrow(try reports.write(Data("{}".utf8), title: longestTitleAnInvitationAllows, date: "2026-12-04", isRehearsal: false))
        XCTAssertNoThrow(try reports.write(Data("{}".utf8), title: longestTitleAnInvitationAllows, date: "2026-12-04", isRehearsal: true))
    }

    func testASavedReportIsHeldUntilItIsMovedOrDeleted() throws {
        let file = try reports.write(Data([0x53, 0x41, 0x50, 0x00, 0xFF]), title: "Interview", date: "2026-12-04", isRehearsal: false)
        XCTAssertTrue(reports.holds(file))
        try FileManager.default.removeItem(at: file)
        XCTAssertFalse(reports.holds(file))
        XCTAssertFalse(reports.holds(directory.appendingPathComponent("missing.sapiens")))
    }

    func testEveryReportAndRehearsalCanBeCopiedOutBeforeSapiensIsRemoved() throws {
        XCTAssertFalse(reports.hasAny)
        let report = try reports.write(Data("session".utf8), title: "Interview", date: "2026-12-04", isRehearsal: false)
        let rehearsal = try reports.write(Data("rehearsal".utf8), title: "Interview", date: "2026-12-03", isRehearsal: true)
        XCTAssertTrue(reports.hasAny)

        let copy = directory.appendingPathComponent("Sapiens reports", isDirectory: true)
        try reports.copyAll(to: copy)
        XCTAssertEqual(try Data(contentsOf: copy.appendingPathComponent("Reports/\(report.lastPathComponent)")), Data("session".utf8))
        XCTAssertEqual(try Data(contentsOf: copy.appendingPathComponent("Rehearsals/\(rehearsal.lastPathComponent)")),
                       Data("rehearsal".utf8))
        XCTAssertNoThrow(try reports.copyAll(to: copy), "a copy kept in the same place again replaces the first")
    }
}
