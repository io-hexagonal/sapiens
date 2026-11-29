// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum ApplicationSupportFolder {
    static let url = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
        .appendingPathComponent("Sapiens", isDirectory: true)
}
