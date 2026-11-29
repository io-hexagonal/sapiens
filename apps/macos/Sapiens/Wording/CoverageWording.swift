// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct CoverageWording {
    let report: SessionReport

    func inWords(locale: Locale = .current, timeZone: TimeZone = .current) -> String {
        let observed = "\(DurationInWords.of(seconds: report.session.secondsCovered)) observed. \(Self.howItEnded(report.session.endedBy))"
        guard let start = report.session.startedAtDate, let end = report.session.endedAtDate else { return observed }
        let zone = DateFormatter()
        zone.locale = locale
        zone.timeZone = timeZone
        zone.dateFormat = "zzz"
        let startedAt = TimeOfDay.inWords(start, locale: locale, timeZone: timeZone)
        let endedAt = TimeOfDay.inWords(end, locale: locale, timeZone: timeZone)
        return "From \(startedAt) to \(endedAt) (\(zone.string(from: start))). \(observed)"
    }

    static func howItEnded(_ endedBy: EndedBy) -> String {
        switch endedBy {
        case .schedule: "It ended on schedule."
        case .candidate: "You ended it."
        }
    }
}
