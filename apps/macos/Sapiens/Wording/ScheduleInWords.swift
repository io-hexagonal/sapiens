// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct ScheduleInWords {
    private static let templateOfADay = "EEEEdMMMM"

    let locale: Locale
    let timeZone: TimeZone

    func day(of moment: Date) -> String {
        let day = formatter()
        day.setLocalizedDateFormatFromTemplate(Self.templateOfADay)
        return day.string(from: moment)
    }

    func time(of moment: Date) -> String {
        let time = formatter()
        time.dateStyle = .none
        time.timeStyle = .short
        return time.string(from: moment)
    }

    private func formatter() -> DateFormatter {
        let formatter = DateFormatter()
        formatter.locale = locale
        formatter.timeZone = timeZone
        return formatter
    }
}
