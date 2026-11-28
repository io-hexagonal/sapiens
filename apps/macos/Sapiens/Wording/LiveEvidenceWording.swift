// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct LiveEvidenceWording {
    struct AppWithAFinding: Identifiable {
        let name: String
        let use: String
        let finding: AIFinding
        var id: String { name }
    }

    struct AppInWords: Identifiable {
        let name: String
        let use: String
        var id: String { name }
    }

    struct NotCoveredLine: Identifiable {
        let what: String
        let detail: String
        let isNewSinceTheFirstSecond: Bool
        var id: String { what }
    }

    static let notProofLine = "It is evidence, not proof: it shows what this program did, not what the candidate did with it."
    static let nothingFound = "Nothing found"
    static let notCovered = "Not covered"
    static let beforeTheFirstApps = "The first apps appear within a few seconds."
    private static let thatAloneIsNotAFinding = "That alone is not a finding."

    let appsWithAFinding: [AppWithAFinding]
    let appsWithFlags: [AppInWords]
    let notCoveredLines: [NotCoveredLine]
    let otherApps: [AppInWords]

    init(_ live: LiveEvidence) {
        let shown = live.apps.filter {
            $0.isUserFacing || live.appsSeenInsideAnAppBundle.contains($0.name) || !$0.flags.isEmpty || $0.finding != nil
        }
        appsWithAFinding = shown.enumerated()
            .compactMap { place, app in app.finding.map { (place, AppWithAFinding(name: app.name, use: app.usageLabel, finding: $0)) } }
            .sorted { ($0.1.finding.level.rank, $0.0) < ($1.1.finding.level.rank, $1.0) }
            .map(\.1)
        appsWithFlags = shown.filter { $0.finding == nil && !$0.flags.isEmpty }.map {
            AppInWords(name: $0.name, use: ($0.flags + [Self.thatAloneIsNotAFinding]).joined(separator: " "))
        }
        let newSinceTheFirstSecond = Set(live.notCoveredSinceTheFirstSecond.map(\.what))
        notCoveredLines = live.notCovered.map {
            NotCoveredLine(what: $0.what, detail: $0.detail, isNewSinceTheFirstSecond: newSinceTheFirstSecond.contains($0.what))
        }
        otherApps = shown.filter { $0.finding == nil && $0.flags.isEmpty }.map { AppInWords(name: $0.name, use: $0.usageLabel) }
    }

    var isEmpty: Bool {
        appsWithAFinding.isEmpty && appsWithFlags.isEmpty && notCoveredLines.isEmpty && otherApps.isEmpty
    }

    var otherAppsInWords: String {
        otherApps.count == 1 ? "1 other app" : "\(otherApps.count) other apps"
    }
}
