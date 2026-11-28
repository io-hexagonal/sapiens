// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

/// Main window: a sidebar with one screen per kind of captured data.
struct DashboardView: View {
    enum Section: String, CaseIterable, Identifiable {
        case live = "Live"
        case evidence = "App evidence"
        case overview = "Overview"
        case timeline = "Timeline"
        case screenshots = "Screenshots"
        case devices = "Audio & Camera"
        case network = "Network"
        case privacy = "What's tracked"
        case settings = "Settings"

        var id: String { rawValue }

        var icon: String {
            switch self {
            case .live: "dot.radiowaves.left.and.right"
            case .evidence: "point.3.connected.trianglepath.dotted"
            case .overview: "chart.bar"
            case .timeline: "list.bullet.rectangle"
            case .screenshots: "photo.on.rectangle"
            case .devices: "mic"
            case .network: "network"
            case .privacy: "hand.raised"
            case .settings: "gearshape"
            }
        }
    }

    @Environment(TrackingEngine.self) private var engine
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
                case .screenshots: ScreenshotsView()
                case .devices: DevicesView()
                case .network: NetworkView()
                case .privacy: PrivacyView()
                case .settings: SettingsView()
                }
            }
            .navigationTitle((selection ?? .live).rawValue)
            .toolbar {
                ToolbarItem(placement: .primaryAction) {
                    Button(engine.isTracking ? "Clock out" : "Clock in") { engine.toggle() }
                        .buttonStyle(.borderedProminent)
                        .tint(engine.isTracking ? .red : .accentColor)
                }
            }
        }
    }
}
