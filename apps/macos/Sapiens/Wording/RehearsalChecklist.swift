// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum RehearsalChecklist {
    struct Row: Equatable, Identifiable {
        let mark: ChecklistMarkKind
        let subject: String
        let reason: String
        let state: String

        var id: String { subject }
    }

    private static let secondsInAMinute: TimeInterval = 60
    private static let observing = "Sapiens observes this Mac"

    static func rows(startedAt: Date, now: Date, coverage: LiveCoverage,
                     locale: Locale = .current, timeZone: TimeZone = .current) -> [Row] {
        let started = Row(mark: .done, subject: "The rehearsal started",
                          reason: "At \(TimeOfDay.inWords(startedAt, locale: locale, timeZone: timeZone)).", state: "Done")
        guard coverage.hasObservedItsFirstSecond else {
            return [started, Row(mark: .toDo, subject: observing, reason: "Reading its first second.", state: "Checking"),
                    Row(mark: .toDo, subject: "What it would not cover", reason: "Known after the first second.", state: "Checking")]
        }
        let observes = Row(mark: .done, subject: observing,
                           reason: "Once a second, for \(howLong(from: startedAt, to: now)) so far.", state: "Working")
        let notCovered = coverage.notCovered.map { Row(mark: .notCovered, subject: $0.what, reason: $0.detail, state: "Would be noted") }
        let everythingIsCovered = Row(mark: .done, subject: "Everything is covered",
                                      reason: "Nothing on this Mac would be noted as not covered.", state: "Fine")
        return [started, observes] + (notCovered.isEmpty ? [everythingIsCovered] : notCovered)
    }

    private static func howLong(from startedAt: Date, to now: Date) -> String {
        switch Int(now.timeIntervalSince(startedAt) / secondsInAMinute) {
        case ..<1: "less than a minute"
        case 1: "1 minute"
        case let minutes: "\(minutes) minutes"
        }
    }
}
