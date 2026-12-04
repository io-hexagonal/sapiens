// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct CoverageWording {
    static let everythingWasCovered = "Everything was covered."
    static let notCovered = "Not covered"

    let session: SessionSummary

    func inWords(locale: Locale = .current, timeZone: TimeZone = .current) -> String {
        let observed = Self.observed(seconds: session.secondsCovered, endedBy: session.endedBy)
        guard let start = session.startedAtDate, let end = session.endedAtDate else { return observed }
        let zone = DateFormatter()
        zone.locale = locale
        zone.timeZone = timeZone
        zone.dateFormat = "zzz"
        let startedAt = TimeOfDay.inWords(start, locale: locale, timeZone: timeZone)
        let endedAt = TimeOfDay.inWords(end, locale: locale, timeZone: timeZone)
        return "From \(startedAt) to \(endedAt) (\(zone.string(from: start))). \(observed)"
    }

    static func observed(seconds: Int, endedBy: EndedBy) -> String {
        "\(DurationInWords.of(seconds: seconds)) observed. \(howItEnded(endedBy))"
    }

    static func howItEnded(_ endedBy: EndedBy) -> String {
        switch endedBy {
        case .schedule: "It ended on schedule."
        case .candidate: "You ended it."
        }
    }
}
