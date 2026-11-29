// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct CoverageWording {
    let report: SessionReport

    func inWords(locale: Locale = .current, timeZone: TimeZone = .current) -> String {
        let observed = "\(DurationInWords.of(seconds: report.session.secondsCovered)) observed. \(howItEnded)"
        guard let start = report.session.startedAtDate, let end = report.session.endedAtDate else { return observed }
        let timeOfDay = formatter(locale, timeZone)
        timeOfDay.timeStyle = .short
        let zone = formatter(locale, timeZone)
        zone.dateFormat = "zzz"
        return "From \(timeOfDay.string(from: start)) to \(timeOfDay.string(from: end)) (\(zone.string(from: start))). \(observed)"
    }

    private var howItEnded: String {
        switch report.session.endedBy {
        case .schedule: "It ended on schedule."
        case .candidate: "You ended it."
        }
    }

    private func formatter(_ locale: Locale, _ timeZone: TimeZone) -> DateFormatter {
        let formatter = DateFormatter()
        formatter.locale = locale
        formatter.timeZone = timeZone
        return formatter
    }
}
