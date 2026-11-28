// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct ReportBody: View {
    private let wording: ReportWording
    private let placesEachFinding: Bool

    @State private var isShowingTheOtherApps: Bool

    init(report: SessionReport, placesEachFinding: Bool = false, isShowingTheOtherApps: Bool = false) {
        wording = ReportWording(report: report)
        self.placesEachFinding = placesEachFinding
        _isShowingTheOtherApps = State(initialValue: isShowingTheOtherApps)
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            Text(verbatim: wording.title)
                .textStyle(.title)
                .accessibilityAddTraits(.isHeader)
            Text(verbatim: wording.summary())
                .textStyle(.reason)
                .padding(.top, Spacing.unit)
                .padding(.bottom, Spacing.betweenRows)
            observed
            if !wording.focusLanes.isEmpty { focusLanes }
            if !wording.appsWithNothingFound.isEmpty { otherApps }
        }
        .fixedSize(horizontal: false, vertical: true)
    }

    private var observed: some View {
        VStack(alignment: .leading, spacing: 0) {
            Hairline()
            AppRow(name: "Covered", use: wording.coverage(),
                   status: wording.hasNoFindings ? StatusLabel(kind: .nothingFound, words: EvidenceWording.nothingFound) : nil) {
                EmptyView()
            }
            ForEach(wording.report.notCovered, id: \.self) { blindSpot in
                Hairline()
                AppRow(name: blindSpot.what, use: blindSpot.detail,
                       status: StatusLabel(kind: .notCovered, words: EvidenceWording.notCovered))
            }
            ForEach(wording.appsWithAFinding) { app in
                if let finding = app.finding {
                    Hairline()
                    findingRow(of: app, finding: finding)
                }
            }
            Hairline()
        }
    }

    private func findingRow(of app: AppReport, finding: SessionFinding) -> some View {
        AppRow(name: app.name, use: ReportWording.use(of: app), isInAReport: true,
               status: StatusLabel(kind: .finding(finding.level), words: finding.label)) {
            EvidenceLedger(lines: finding.evidence, notProofLine: EvidenceWording.notProofLine)
            if placesEachFinding, let placement = RehearsalPlacement.of(finding, under: wording.report.invitation) {
                Text(verbatim: placement)
                    .textStyle(.body)
                    .fixedSize(horizontal: false, vertical: true)
                    .padding(.top, Spacing.betweenRows)
            }
        }
    }

    private var focusLanes: some View {
        VStack(alignment: .leading, spacing: 0) {
            Text("Which app was in front")
                .textStyle(.heading)
                .accessibilityAddTraits(.isHeader)
            Text("From the start of the session to its end. Times when no app was in front are left out. The report names apps and nothing inside them.")
                .textStyle(.small)
                .fixedSize(horizontal: false, vertical: true)
                .padding(.top, Spacing.unit)
                .padding(.bottom, Spacing.unit * 2)
            ForEach(wording.focusLanes) { lane in
                Hairline()
                FocusLaneRow(lane: lane)
            }
            Hairline()
        }
        .padding(.top, Spacing.underTheSub)
    }

    private var otherApps: some View {
        VStack(alignment: .leading, spacing: 0) {
            AppRow(name: EvidenceWording.otherApps(wording.appsWithNothingFound.count),
                   status: StatusLabel(kind: .nothingFound, words: EvidenceWording.nothingFound)) {
                VStack(alignment: .leading, spacing: Spacing.unit * 2) {
                    Button(isShowingTheOtherApps ? "Hide them" : "Show them") { isShowingTheOtherApps.toggle() }
                        .buttonStyle(.plain)
                        .foregroundStyle(Palette.onGlassSecondary)
                        .textStyle(.reason)
                    if isShowingTheOtherApps {
                        ForEach(wording.appsWithNothingFound) { app in
                            VStack(alignment: .leading, spacing: 1) {
                                Text(verbatim: app.name).textStyle(.body)
                                Text(verbatim: ReportWording.use(of: app))
                                    .textStyle(.reason)
                                    .fixedSize(horizontal: false, vertical: true)
                            }
                        }
                    }
                }
                .padding(.top, Spacing.unit)
            }
            Hairline()
        }
        .padding(.top, wording.focusLanes.isEmpty ? 0 : Spacing.betweenRows)
    }
}

#if DEBUG
#Preview {
    OnGlass(depth: .deep) {
        ReportBody(report: PreviewFixtures.reportOfARehearsal.report, placesEachFinding: true, isShowingTheOtherApps: true)
            .frame(width: Width.invitationFlow - 2 * Spacing.windowSides)
    }
}
#endif
