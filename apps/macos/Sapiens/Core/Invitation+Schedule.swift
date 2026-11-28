// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

extension Invitation {
    var startsAtDate: Date? {
        ISO8601DateFormatter().date(from: startsAt)
    }
}
