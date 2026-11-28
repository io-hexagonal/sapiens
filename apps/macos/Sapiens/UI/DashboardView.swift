// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct DashboardView: View {
    enum Section: String, CaseIterable, Identifiable {
        case live = "Live"
        case evidence = "App evidence"
        case overview = "Overview"
        case timeline = "Timeline"
        case devices = "Audio & Camera"
        case network = "Network"
        case privacy = "What's observed"
        case settings = "Settings"

        var id: String { rawValue }

        var icon: String {
            switch self {
            case .live: "dot.radiowaves.left.and.right"
            case .evidence: "point.3.connected.trianglepath.dotted"
            case .overview: "chart.bar"
            case .timeline: "list.bullet.rectangle"
            case .devices: "mic"
            case .network: "network"
            case .privacy: "hand.raised"
            case .settings: "gearshape"
            }
        }
    }

    @Environment(SessionEngine.self) private var engine
    @State private var selection: Section? = .live

    var body: some View {
        NavigationSplitView {
            List(Section.allCases, selection: $selection) { section in
                Label(section.rawValue, systemImage: section.icon).tag(section)
            }
            .navigationSplitViewColumnWidth(min: 180, ideal: 200)
        } detail: {
            Group {
                switch selection ?? .live {
                case .live: LiveView()
                case .evidence: AppEvidenceView()
                case .overview: OverviewView()
                case .timeline: TimelineListView()
                case .devices: DevicesView()
                case .network: NetworkView()
                case .privacy: PrivacyView()
                case .settings: SettingsView()
                }
            }
            .navigationTitle((selection ?? .live).rawValue)
            .toolbar {
                ToolbarItem(placement: .primaryAction) {
                    Button(engine.isSessionRunning ? "End session" : "Start session") { engine.beginOrEndSession() }
                        .buttonStyle(.borderedProminent)
                        .tint(engine.isSessionRunning ? .red : .accentColor)
                }
            }
        }
    }
}
