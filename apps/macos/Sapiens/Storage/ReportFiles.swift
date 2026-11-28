// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct ReportFiles {
    private static let endOfAFileName = ".sapiens.json"
    private static let mostBytesInAFileName = 255
    private static let folderOfSessions = "Reports"
    private static let folderOfRehearsals = "Rehearsals"
    private static let separatorsOfAPath: Set<Unicode.Scalar> = ["/", ":"]
    private static let standInForACharacterAFileNameCannotHold: Character = "-"

    let directory: URL

    func folder(isRehearsal: Bool) -> URL {
        directory.appendingPathComponent(isRehearsal ? Self.folderOfRehearsals : Self.folderOfSessions, isDirectory: true)
    }

    func write(_ reportAsTheCoreWroteIt: Data, title: String, date: String, isRehearsal: Bool) throws -> URL {
        let folder = folder(isRehearsal: isRehearsal)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        let file = folder.appendingPathComponent(Self.fileName(title: title, date: date), isDirectory: false)
        try reportAsTheCoreWroteIt.write(to: file, options: .atomic)
        return file
    }

    func write(_ reportAsTheCoreWroteIt: Data, to file: URL) throws {
        try reportAsTheCoreWroteIt.write(to: file, options: .atomic)
    }

    static func fileName(title: String, date: String) -> String {
        let afterTheTitle = " \(date)\(endOfAFileName)"
        var titleThatFits = String(title.map { isAllowedInAFileName($0) ? $0 : standInForACharacterAFileNameCannotHold })
        while !titleThatFits.isEmpty, titleThatFits.utf8.count + afterTheTitle.utf8.count > mostBytesInAFileName {
            titleThatFits.removeLast()
        }
        return titleThatFits + afterTheTitle
    }

    private static func isAllowedInAFileName(_ character: Character) -> Bool {
        !character.unicodeScalars.contains { separatorsOfAPath.contains($0) || $0.properties.generalCategory == .control }
    }
}
