// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct HeldInvitation {
    private struct SessionUnderway: Codable {
        let startedAt: Date
    }

    private static let fileName = "Held invitation.json"
    private static let fileNameOfTheSessionUnderway = "Session underway.json"

    let folder: URL

    private var file: URL {
        folder.appendingPathComponent(Self.fileName, isDirectory: false)
    }

    private var fileOfTheSessionUnderway: URL {
        folder.appendingPathComponent(Self.fileNameOfTheSessionUnderway, isDirectory: false)
    }

    func read() -> Invitation? {
        guard let held = try? Data(contentsOf: file) else { return nil }
        return try? JSONDecoder().decode(Invitation.self, from: held)
    }

    func hold(_ invitation: Invitation) {
        try? FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        try? JSONEncoder().encode(invitation).write(to: file, options: .atomic)
    }

    func release() {
        try? FileManager.default.removeItem(at: file)
        forgetTheSessionUnderway()
    }

    func noteASessionUnderway(startedAt: Date) {
        try? FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        try? JSONEncoder().encode(SessionUnderway(startedAt: startedAt)).write(to: fileOfTheSessionUnderway, options: .atomic)
    }

    func momentASessionStillUnderwayStarted() -> Date? {
        guard let noted = try? Data(contentsOf: fileOfTheSessionUnderway) else { return nil }
        return (try? JSONDecoder().decode(SessionUnderway.self, from: noted))?.startedAt
    }

    func forgetTheSessionUnderway() {
        try? FileManager.default.removeItem(at: fileOfTheSessionUnderway)
    }
}
