// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

extension SessionSummary {
    var startedAtDate: Date? {
        UtcTimestamp.moment(startedAt)
    }

    var endedAtDate: Date? {
        UtcTimestamp.moment(endedAt)
    }
}
