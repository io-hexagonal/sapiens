// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct ReportFiles {
    private static let endOfTheNameOfASealedReport = ".sapiens"
    private static let endOfTheNameOfARehearsal = ".sapiens.json"
    private static let mostBytesInAFileName = 255
    private static let folderOfSealedReports = "Reports"
    private static let folderOfRehearsals = "Rehearsals"
    private static let separatorsOfAPath: Set<Unicode.Scalar> = ["/", ":"]
    private static let standInForACharacterAFileNameCannotHold: Character = "-"
    private static let titleOfARehearsalWithNoInvitation = "Rehearsal"
    private static let lengthOfTheDateInATimestamp = "2026-12-04".count

    let directory: URL

    func folder(isRehearsal: Bool) -> URL {
        directory.appendingPathComponent(isRehearsal ? Self.folderOfRehearsals : Self.folderOfSealedReports, isDirectory: true)
    }

    func write(_ sealedReportOrRehearsal: Data, for report: SessionReport) throws -> URL {
        try write(sealedReportOrRehearsal, title: Self.title(of: report), date: Self.date(of: report), isRehearsal: report.session.isRehearsal)
    }

    func write(_ sealedReportOrRehearsal: Data, title: String, date: String, isRehearsal: Bool) throws -> URL {
        let folder = folder(isRehearsal: isRehearsal)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        let file = folder.appendingPathComponent(Self.fileName(title: title, date: date, isRehearsal: isRehearsal), isDirectory: false)
        try sealedReportOrRehearsal.write(to: file, options: .atomic)
        return file
    }

    func write(_ sealedReportOrRehearsal: Data, to file: URL) throws {
        try sealedReportOrRehearsal.write(to: file, options: .atomic)
    }

    func holds(_ file: URL) -> Bool {
        FileManager.default.isReadableFile(atPath: file.path)
    }

    var hasAny: Bool {
        foldersOfReportsAndRehearsals.contains { !((try? FileManager.default.contentsOfDirectory(atPath: $0.path)) ?? []).isEmpty }
    }

    func copyAll(to destination: URL) throws {
        let files = FileManager.default
        if files.fileExists(atPath: destination.path) { try files.removeItem(at: destination) }
        try files.createDirectory(at: destination, withIntermediateDirectories: true)
        for folder in foldersOfReportsAndRehearsals where files.fileExists(atPath: folder.path) {
            try files.copyItem(at: folder, to: destination.appendingPathComponent(folder.lastPathComponent, isDirectory: true))
        }
    }

    private var foldersOfReportsAndRehearsals: [URL] {
        [folder(isRehearsal: false), folder(isRehearsal: true)]
    }

    static func fileName(of report: SessionReport) -> String {
        fileName(title: title(of: report), date: date(of: report), isRehearsal: report.session.isRehearsal)
    }

    static func fileName(title: String, date: String, isRehearsal: Bool) -> String {
        let afterTheTitle = " \(date)\(isRehearsal ? endOfTheNameOfARehearsal : endOfTheNameOfASealedReport)"
        var titleThatFits = String(title.map { isAllowedInAFileName($0) ? $0 : standInForACharacterAFileNameCannotHold })
        while !titleThatFits.isEmpty, titleThatFits.utf8.count + afterTheTitle.utf8.count > mostBytesInAFileName {
            titleThatFits.removeLast()
        }
        return titleThatFits + afterTheTitle
    }

    private static func title(of report: SessionReport) -> String {
        report.invitation?.title ?? titleOfARehearsalWithNoInvitation
    }

    private static func date(of report: SessionReport) -> String {
        String(report.session.startedAt.prefix(lengthOfTheDateInATimestamp))
    }

    private static func isAllowedInAFileName(_ character: Character) -> Bool {
        !character.unicodeScalars.contains { separatorsOfAPath.contains($0) || $0.properties.generalCategory == .control }
    }
}
