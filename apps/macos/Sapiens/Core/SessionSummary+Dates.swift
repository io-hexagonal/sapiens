// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

extension SessionSummary {
    var startedAtDate: Date? {
        ISO8601DateFormatter().date(from: startedAt)
    }

    var endedAtDate: Date? {
        ISO8601DateFormatter().date(from: endedAt)
    }
}
