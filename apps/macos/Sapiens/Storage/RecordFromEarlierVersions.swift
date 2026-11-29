// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct RecordFromEarlierVersions {
    private static let fileName = "store.json"

    let folder: URL

    func delete() {
        try? FileManager.default.removeItem(at: folder.appendingPathComponent(Self.fileName, isDirectory: false))
    }
}
