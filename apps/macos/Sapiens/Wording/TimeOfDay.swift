// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum TimeOfDay {
    static func inWords(_ moment: Date, locale: Locale = .current, timeZone: TimeZone = .current) -> String {
        let formatter = DateFormatter()
        formatter.locale = locale
        formatter.timeZone = timeZone
        formatter.dateStyle = .none
        formatter.timeStyle = .short
        return formatter.string(from: moment)
    }
}
