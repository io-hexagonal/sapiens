// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class ReportFilesTests: XCTestCase {
    private var directory: URL!
    private var reports: ReportFiles!

    override func setUpWithError() throws {
        directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        reports = ReportFiles(folder: directory)
    }

    override func tearDownWithError() throws {
        try? FileManager.default.removeItem(at: directory)
    }

    func testAReportIsWrittenByteForByteToAFileNamedAfterItsTitleAndDate() throws {
        let report = Data("{\"version\":1,  \"apps\":[]}\n".utf8)
        let file = try reports.write(report, for: .example(title: "Senior engineer interview"))
        XCTAssertEqual(file.lastPathComponent, "Senior engineer interview 2026-12-04.sapiens")
        XCTAssertEqual(file.deletingLastPathComponent().standardizedFileURL,
                       directory.appendingPathComponent("Reports", isDirectory: true).standardizedFileURL)
        XCTAssertEqual(try Data(contentsOf: file), report)
    }

    func testTheReportOfARehearsalIsKeptApartFromTheReportsOfSessions() throws {
        let ofTheSession = try reports.write(Data("session".utf8), for: .example())
        let ofTheRehearsal = try reports.write(Data("rehearsal".utf8), for: .example(isRehearsal: true))
        XCTAssertEqual(ofTheRehearsal.deletingLastPathComponent().lastPathComponent, "Rehearsals")
        XCTAssertEqual(ofTheSession.lastPathComponent, "Interview 2026-12-04.sapiens", "sealed, so not named as JSON")
        XCTAssertEqual(ofTheRehearsal.lastPathComponent, "Interview 2026-12-04.sapiens.json", "plain, as the core wrote it")
        XCTAssertEqual(try Data(contentsOf: ofTheSession), Data("session".utf8), "the rehearsal did not replace it")
        XCTAssertEqual(try FileManager.default.contentsOfDirectory(atPath: ofTheSession.deletingLastPathComponent().path),
                       [ofTheSession.lastPathComponent])
    }

    func testALaterReportWithTheSameTitleAndDateIsKeptBesideTheEarlierOneUnderANameOfItsOwn() throws {
        let earlier = try reports.write(Data("earlier".utf8), for: .example())
        let later = try reports.write(Data("later".utf8), for: .example())
        let third = try reports.write(Data("third".utf8), for: .example())
        XCTAssertEqual([earlier, later, third].map(\.lastPathComponent),
                       ["Interview 2026-12-04.sapiens", "Interview 2026-12-04 2.sapiens", "Interview 2026-12-04 3.sapiens"])
        XCTAssertEqual(try Data(contentsOf: earlier), Data("earlier".utf8), "the report of the first session is not lost")
        XCTAssertEqual(try Data(contentsOf: later), Data("later".utf8))

        try FileManager.default.removeItem(at: earlier)
        XCTAssertEqual(try reports.write(Data("again".utf8), for: .example()), earlier, "a name that is free again is used")
    }

    func testALaterRehearsalWithTheSameTitleAndDateReplacesTheEarlierOneBecauseARehearsalIsNeverSent() throws {
        let earlier = try reports.write(Data("earlier".utf8), for: .example(isRehearsal: true))
        let later = try reports.write(Data("later".utf8), for: .example(isRehearsal: true))
        XCTAssertEqual(later, earlier)
        XCTAssertEqual(try Data(contentsOf: later), Data("later".utf8))
    }

    func testATitleTooLongForAFileNameStillLeavesRoomForThePlaceAmongReportsOfTheSameName() throws {
        let longestTitleAnInvitationAllows = String(repeating: "👩‍💻", count: 120)
        _ = try reports.write(Data("earlier".utf8), for: .example(title: longestTitleAnInvitationAllows))
        let later = try reports.write(Data("later".utf8), for: .example(title: longestTitleAnInvitationAllows))
        XCTAssertLessThanOrEqual(later.lastPathComponent.utf8.count, 255)
        XCTAssertTrue(later.lastPathComponent.hasSuffix(" 2026-12-04 2.sapiens"), later.lastPathComponent)
    }

    func testWhatAFileNameCannotHoldIsReplacedInTheTitle() throws {
        XCTAssertEqual(ReportFiles.fileName(of: .example(title: "Front/back end: round 2\n")),
                       "Front-back end- round 2- 2026-12-04.sapiens")
        XCTAssertEqual(ReportFiles.fileName(of: .example(title: "Front/back end: round 2\n", isRehearsal: true)),
                       "Front-back end- round 2- 2026-12-04.sapiens.json")
        let file = try reports.write(Data("{}".utf8), for: .example(title: "../../outside"))
        XCTAssertEqual(file.deletingLastPathComponent().lastPathComponent, "Reports")
        XCTAssertEqual(file.lastPathComponent, "-.-..-outside 2026-12-04.sapiens")
    }

    func testATitleThatStartsWithADotDoesNotMakeAHiddenFile() {
        XCTAssertEqual(ReportFiles.fileName(of: .example(title: ".NET developer")), "-NET developer 2026-12-04.sapiens")
        XCTAssertEqual(ReportFiles.fileName(of: .example(title: "A .NET developer")), "A .NET developer 2026-12-04.sapiens")
    }

    func testATitleTooLongForAFileNameIsCutBetweenCharactersAndKeepsItsDateAndEnding() throws {
        let longestTitleAnInvitationAllows = String(repeating: "👩‍💻", count: 120)
        let name = ReportFiles.fileName(of: .example(title: longestTitleAnInvitationAllows, isRehearsal: true))
        XCTAssertLessThanOrEqual(name.utf8.count, 255)
        XCTAssertTrue(name.hasSuffix(" 2026-12-04.sapiens.json"), name)
        XCTAssertEqual(name.count, 21 + " 2026-12-04.sapiens.json".count, "whole characters, as many as fit")
        let nameOfASealedReport = ReportFiles.fileName(of: .example(title: longestTitleAnInvitationAllows))
        XCTAssertLessThanOrEqual(nameOfASealedReport.utf8.count, 255)
        XCTAssertTrue(nameOfASealedReport.hasSuffix(" 2026-12-04.sapiens"), nameOfASealedReport)
        XCTAssertNoThrow(try reports.write(Data("{}".utf8), for: .example(title: longestTitleAnInvitationAllows)))
        XCTAssertNoThrow(try reports.write(Data("{}".utf8), for: .example(title: longestTitleAnInvitationAllows, isRehearsal: true)))
    }

    func testASavedReportIsHeldUntilItIsMovedOrDeleted() throws {
        let file = try reports.write(Data([0x53, 0x41, 0x50, 0x00, 0xFF]), for: .example())
        XCTAssertTrue(reports.holds(file))
        try FileManager.default.removeItem(at: file)
        XCTAssertFalse(reports.holds(file))
        XCTAssertFalse(reports.holds(directory.appendingPathComponent("missing.sapiens")))
    }

    func testEveryReportAndRehearsalCanBeCopiedOutBeforeSapiensIsRemoved() throws {
        XCTAssertFalse(reports.hasAny)
        let report = try reports.write(Data("session".utf8), for: .example())
        let rehearsal = try reports.write(Data("rehearsal".utf8), for: .example(startedAt: "2026-12-03T10:02:11Z", isRehearsal: true))
        XCTAssertTrue(reports.hasAny)

        let copy = directory.appendingPathComponent("Sapiens reports", isDirectory: true)
        try reports.copyAll(to: copy)
        XCTAssertEqual(try Data(contentsOf: copy.appendingPathComponent("Reports/\(report.lastPathComponent)")), Data("session".utf8))
        XCTAssertEqual(try Data(contentsOf: copy.appendingPathComponent("Rehearsals/\(rehearsal.lastPathComponent)")),
                       Data("rehearsal".utf8))
        XCTAssertNoThrow(try reports.copyAll(to: copy), "a copy kept in the same place again replaces the first")
    }
}
