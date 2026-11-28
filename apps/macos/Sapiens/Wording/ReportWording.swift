// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct ReportWording {
    struct FocusLane: Equatable, Identifiable {
        struct Stretch: Equatable {
            let fromSecond: Int
            let toSecond: Int
            let startShare: Double
            let widthShare: Double
        }

        let app: String
        let secondsInFront: Int
        let stretches: [Stretch]
        var id: String { app }

        var timeInFront: String {
            DurationInWords.of(seconds: secondsInFront)
        }

        var inWords: String {
            let fromTo = stretches.map {
                "\(DurationInWords.offsetFromStart(seconds: $0.fromSecond)) to \(DurationInWords.offsetFromStart(seconds: $0.toSecond))"
            }
            return "\(app) was in front from \(fromTo.joined(separator: ", and from "))."
        }
    }

    static let titleOfASessionWithNoInvitation = "A session with no invitation"
    static let notProofLine = "It is evidence, not proof: it shows what this program did, not what the candidate did with it."
    static let nothingFound = "Nothing found"
    static let notCovered = "Not covered"
    private static let noPolicyToCompareWith = "There was no invitation, so there is no policy to compare it with."

    static func otherApps(_ count: Int) -> String {
        count == 1 ? "1 other app" : "\(count) other apps"
    }

    static func use(of app: AppReport) -> String {
        let timeInEachKindOfUse = app.secondsByUsage
            .filter { $0.seconds > 0 }
            .map { "\($0.label) for \(DurationInWords.of(seconds: $0.seconds))" }
        let timeOnTheMicrophone = app.microphoneSeconds > 0 ? ["Used the microphone for \(DurationInWords.of(seconds: app.microphoneSeconds))"] : []
        return (timeInEachKindOfUse + timeOnTheMicrophone + ["\(app.usageAtTheEndLabel) when the session ended"]).joined(separator: ". ")
    }

    let report: SessionReport

    var title: String {
        report.invitation?.title ?? Self.titleOfASessionWithNoInvitation
    }

    var hasNoFindings: Bool {
        report.apps.allSatisfy { $0.finding == nil }
    }

    var appsWithAFinding: [AppReport] {
        report.apps.enumerated()
            .compactMap { place, app in app.finding.map { (rank: $0.level.rank, place: place, app: app) } }
            .sorted { ($0.rank, $0.place) < ($1.rank, $1.place) }
            .map(\.app)
    }

    var appsWithNothingFound: [AppReport] {
        report.apps.filter { $0.finding == nil }
    }

    var focusLanes: [FocusLane] {
        let sessionSeconds = max(report.session.secondsCovered, report.timeline.map(\.toSecond).max() ?? 0)
        var appsAlreadyInALane = Set<String>()
        let apps = report.timeline.map(\.app).filter { appsAlreadyInALane.insert($0).inserted }
        return apps.map { app in
            let stretches = report.timeline.filter { $0.app == app }.map {
                FocusLane.Stretch(fromSecond: $0.fromSecond, toSecond: $0.toSecond,
                                  startShare: Double($0.fromSecond) / Double(sessionSeconds),
                                  widthShare: Double($0.toSecond - $0.fromSecond) / Double(sessionSeconds))
            }
            return FocusLane(app: app, secondsInFront: stretches.reduce(0) { $0 + $1.toSecond - $1.fromSecond }, stretches: stretches)
        }
    }

    func summary(locale: Locale = .current, timeZone: TimeZone = .current) -> String {
        let day = report.session.startedAtDate.map { formatter(locale, timeZone, template: "EEEEdMMMMy").string(from: $0) } ?? ""
        guard let invitation = report.invitation else { return "\(day). \(Self.noPolicyToCompareWith)" }
        return "\(invitation.company). \(day). \(InvitationWording.inWords(invitation.policy))"
    }

    func coverage(locale: Locale = .current, timeZone: TimeZone = .current) -> String {
        let observed = "\(DurationInWords.of(seconds: report.session.secondsCovered)) observed. \(howTheSessionEnded)"
        guard let start = report.session.startedAtDate, let end = report.session.endedAtDate else { return observed }
        let timeOfDay = formatter(locale, timeZone)
        timeOfDay.timeStyle = .short
        let zone = formatter(locale, timeZone)
        zone.dateFormat = "zzz"
        return "\(timeOfDay.string(from: start)) to \(timeOfDay.string(from: end)) (\(zone.string(from: start))). \(observed)"
    }

    private var howTheSessionEnded: String {
        switch report.session.endedBy {
        case .schedule: "It ended on schedule."
        case .candidate: "The candidate ended it."
        }
    }

    private func formatter(_ locale: Locale, _ timeZone: TimeZone, template: String? = nil) -> DateFormatter {
        let formatter = DateFormatter()
        formatter.locale = locale
        formatter.timeZone = timeZone
        if let template { formatter.setLocalizedDateFormatFromTemplate(template) }
        return formatter
    }
}
