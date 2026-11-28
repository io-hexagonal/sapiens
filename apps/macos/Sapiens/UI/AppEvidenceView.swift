// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

/// Every app as a node with its six surfaces, and the verdict from reading them together.
struct AppEvidenceView: View {
    @Environment(TrackingEngine.self) private var engine
    @Environment(EvidenceMonitor.self) private var monitor
    @State private var showBackground = false
    @State private var expanded: Set<String> = []

    var body: some View {
        let apps = flaggedFirst(monitor.apps.filter {
            showBackground || $0.isUserFacing || $0.isBundledApp || !$0.flags.isEmpty || $0.ai != nil
        })
        VStack(alignment: .leading, spacing: 0) {
            HStack {
                Text("Each app is judged from six surfaces over the last minute. Open a row to see the evidence.")
                    .foregroundStyle(.secondary)
                Spacer()
                Toggle("Show background processes", isOn: $showBackground)
            }
            .padding(12)

            if engine.isTracking, !monitor.notes.isEmpty {
                VStack(alignment: .leading, spacing: 4) {
                    ForEach(monitor.notes, id: \.self) { note in
                        Label(note, systemImage: "eye.slash").foregroundStyle(.orange)
                    }
                }
                .font(.callout)
                .padding(.horizontal, 12)
                .padding(.bottom, 8)
            }

            if !engine.isTracking {
                ContentUnavailableView("Clock in to start collecting evidence", systemImage: "point.3.connected.trianglepath.dotted",
                                       description: Text("Evidence is sampled once a second while you are clocked in, and kept in memory only."))
            } else if apps.isEmpty {
                ContentUnavailableView("Collecting…", systemImage: "hourglass")
            } else {
                List(apps) { app in
                    DisclosureGroup(isExpanded: binding(for: app.id)) {
                        ForEach(app.leaves) { leaf in
                            HStack(alignment: .firstTextBaseline, spacing: 8) {
                                Circle().fill(leaf.active ? Color.green : Color.secondary.opacity(0.4)).frame(width: 7, height: 7)
                                Text(leaf.name).frame(width: 120, alignment: .leading)
                                Text(leaf.detail).foregroundStyle(.secondary).lineLimit(2)
                            }
                        }
                        if let ai = app.ai {
                            ForEach(ai.evidence, id: \.self) { line in
                                Label(line, systemImage: "sparkles").foregroundStyle(aiColor(ai.level))
                            }
                        }
                        ForEach(app.flags, id: \.self) { flag in
                            Label(flag, systemImage: "exclamationmark.triangle").foregroundStyle(.orange)
                        }
                        if !app.totals.isEmpty {
                            Text("Since clock-in: " + totals(app))
                                .font(.caption)
                                .foregroundStyle(.secondary)
                        }
                    } label: {
                        VStack(alignment: .leading, spacing: 2) {
                            HStack(spacing: 8) {
                                Text(app.name).font(.headline)
                                Text(app.assessmentLabel)
                                    .font(.caption.weight(.medium))
                                    .padding(.horizontal, 7)
                                    .padding(.vertical, 2)
                                    .background(color(app.assessment).opacity(0.18), in: Capsule())
                                    .foregroundStyle(color(app.assessment))
                                if let ai = app.ai {
                                    Label(ai.label, systemImage: "sparkles")
                                        .font(.caption.weight(.medium))
                                        .padding(.horizontal, 7)
                                        .padding(.vertical, 2)
                                        .background(aiColor(ai.level).opacity(0.18), in: Capsule())
                                        .foregroundStyle(aiColor(ai.level))
                                }
                                if !app.flags.isEmpty {
                                    Image(systemName: "exclamationmark.triangle.fill").foregroundStyle(.orange)
                                }
                            }
                            Text(app.reason).font(.callout).foregroundStyle(.secondary)
                        }
                        .padding(.vertical, 2)
                    }
                }
            }
        }
    }

    private func binding(for id: String) -> Binding<Bool> {
        Binding(get: { expanded.contains(id) },
                set: { if $0 { expanded.insert(id) } else { expanded.remove(id) } })
    }

    /// Apps with an AI verdict first, most serious first; the core's order is kept within each group.
    private func flaggedFirst(_ apps: [AppEvidence]) -> [AppEvidence] {
        let rank = { (app: AppEvidence) in app.ai?.level.rank ?? Int.max }
        return apps.enumerated()
            .sorted { (rank($0.element), $0.offset) < (rank($1.element), $1.offset) }
            .map(\.element)
    }

    private func totals(_ app: AppEvidence) -> String {
        app.totals
            .map { "\($0.label.lowercased()) \(Format.duration(TimeInterval($0.seconds)))" }
            .joined(separator: " · ")
    }

    private func aiColor(_ level: AIFinding.Level) -> Color {
        switch level {
        case .hiddenAssistant: .red
        case .suspected: .orange
        case .aiUse: .purple
        }
    }

    private func color(_ assessment: Assessment) -> Color {
        switch assessment {
        case .activeUse: .green
        case .passiveUse: .blue
        case .background: .orange
        case .idle: .secondary
        }
    }
}
