// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum UtcTimestamp {
    private static let startsTheFractionOfASecond: Character = "."

    static func moment(_ timestamp: String) -> Date? {
        let formatter = ISO8601DateFormatter()
        if timestamp.contains(startsTheFractionOfASecond) { formatter.formatOptions.insert(.withFractionalSeconds) }
        return formatter.date(from: timestamp)
    }

    static func of(_ moment: Date) -> String {
        ISO8601DateFormatter().string(from: moment)
    }
}
