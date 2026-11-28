// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct HeldInvitation {
    private static let fileName = "Held invitation.json"

    let folder: URL

    private var file: URL {
        folder.appendingPathComponent(Self.fileName, isDirectory: false)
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
    }
}
