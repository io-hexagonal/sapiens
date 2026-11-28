// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct LiveEvidenceList: View {
    private enum Row: Identifiable {
        case finding(LiveEvidenceWording.AppWithAFinding)
        case flags(LiveEvidenceWording.AppInWords)
        case notCovered(LiveEvidenceWording.NotCoveredLine)
        case otherApps

        var id: String {
            switch self {
            case .finding(let app): "finding \(app.id)"
            case .flags(let app): "flags \(app.id)"
            case .notCovered(let line): "not covered \(line.id)"
            case .otherApps: "other apps"
            }
        }
    }

    let evidence: LiveEvidenceWording

    @State private var isShowingTheOtherApps: Bool

    init(evidence: LiveEvidenceWording, isShowingTheOtherApps: Bool = false) {
        self.evidence = evidence
        _isShowingTheOtherApps = State(initialValue: isShowingTheOtherApps)
    }

    var body: some View {
        if evidence.isEmpty {
            Text(verbatim: LiveEvidenceWording.beforeTheFirstApps)
                .textStyle(.reason)
                .padding(.vertical, Spacing.aroundARow)
        } else {
            VStack(alignment: .leading, spacing: 0) {
                ForEach(rows) { row in
                    if row.id != rows.first?.id { Hairline() }
                    view(of: row)
                }
            }
        }
    }

    private var rows: [Row] {
        evidence.appsWithAFinding.map(Row.finding) + evidence.appsWithFlags.map(Row.flags)
            + evidence.notCoveredLines.map(Row.notCovered) + (evidence.otherApps.isEmpty ? [] : [.otherApps])
    }

    @ViewBuilder private func view(of row: Row) -> some View {
        switch row {
        case .finding(let app):
            AppRow(name: app.name, use: app.use, status: StatusLabel(kind: .finding(app.finding.level), words: app.finding.label)) {
                EvidenceLedger(lines: app.finding.evidence, notProofLine: LiveEvidenceWording.notProofLine)
            }
        case .flags(let app):
            AppRow(name: app.name, use: app.use, status: StatusLabel(kind: .nothingFound, words: LiveEvidenceWording.nothingFound))
        case .notCovered(let line):
            AppRow(name: line.what, use: line.detail, isNew: line.isNewSinceTheFirstSecond,
                   status: StatusLabel(kind: .notCovered, words: LiveEvidenceWording.notCovered))
        case .otherApps:
            otherApps
        }
    }

    private var otherApps: some View {
        AppRow(name: evidence.otherAppsInWords, status: StatusLabel(kind: .nothingFound, words: LiveEvidenceWording.nothingFound)) {
            VStack(alignment: .leading, spacing: Spacing.unit * 2) {
                Button(isShowingTheOtherApps ? "Hide them" : "Show them") { isShowingTheOtherApps.toggle() }
                    .buttonStyle(.plain)
                    .foregroundStyle(Palette.onGlassSecondary)
                    .textStyle(.reason)
                if isShowingTheOtherApps {
                    ForEach(evidence.otherApps) { app in
                        HStack(alignment: .firstTextBaseline, spacing: Spacing.betweenRows) {
                            Text(verbatim: app.name).textStyle(.body)
                            Text(verbatim: app.use).textStyle(.reason)
                        }
                    }
                }
            }
            .padding(.top, Spacing.unit)
        }
    }
}

#if DEBUG
#Preview {
    OnGlass(depth: .deep) {
        LiveEvidenceList(evidence: LiveEvidenceWording(PreviewFixtures.liveAtTheDesk), isShowingTheOtherApps: true)
            .frame(width: Width.invitationFlow - 2 * Spacing.windowSides)
    }
}
#endif
