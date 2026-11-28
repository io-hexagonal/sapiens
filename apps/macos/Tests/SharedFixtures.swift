// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum SharedFixtures {
    static let repositoryRoot = URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()

    static func format(_ fileName: String) throws -> Data {
        try Data(contentsOf: repositoryRoot.appendingPathComponent("core/fixtures/formats").appendingPathComponent(fileName))
    }

    static func wording(_ fileName: String) throws -> Data {
        try Data(contentsOf: repositoryRoot.appendingPathComponent("core/fixtures/wording").appendingPathComponent(fileName))
    }
}
