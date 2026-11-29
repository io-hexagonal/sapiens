// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct ScheduleInWords {
    private static let templateOfADay = "EEEEdMMMM"

    let locale: Locale
    let timeZone: TimeZone

    func day(of moment: Date) -> String {
        let day = DateFormatter()
        day.locale = locale
        day.timeZone = timeZone
        day.setLocalizedDateFormatFromTemplate(Self.templateOfADay)
        return day.string(from: moment)
    }

    func time(of moment: Date) -> String {
        TimeOfDay.inWords(moment, locale: locale, timeZone: timeZone)
    }
}
