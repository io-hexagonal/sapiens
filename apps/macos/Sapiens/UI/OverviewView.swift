// SPDX-License-Identifier: AGPL-3.0-only
import Charts
import SwiftUI

/// Today's totals: tracked time, active vs idle, input activity, top apps and sites.
struct OverviewView: View {
    @Environment(ActivityStore.self) private var store
    @Environment(Permissions.self) private var permissions

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 20) {
                if !permissions.accessibility || !permissions.screenRecording {
                    Label("Some permissions are missing, so part of the data won't be captured. See \"What's tracked\".",
                          systemImage: "exclamationmark.triangle")
                        .foregroundStyle(.orange)
                }

                let samples = store.todaySamples
                LazyVGrid(columns: [GridItem(.adaptive(minimum: 150), spacing: 12)], spacing: 12) {
                    StatTile(title: "Tracked today", value: Format.duration(store.trackedToday))
                    StatTile(title: "Active", value: Format.duration(store.timeToday(.active)))
                    StatTile(title: "Idle", value: Format.duration(store.timeToday(.idle)))
                    StatTile(title: "Activity level", value: "\(Int((store.activityLevelToday * 100).rounded()))%")
                    StatTile(title: "Key presses", value: "\(samples.reduce(0) { $0 + $1.keyPresses })")
                    StatTile(title: "Mouse clicks", value: "\(samples.reduce(0) { $0 + $1.mouseClicks })")
                }

                let apps = Array(store.appUsageToday.prefix(8))
                GroupBox("Time per application") {
                    if apps.isEmpty {
                        EmptyNote("Clock in to start collecting data.")
                    } else {
                        Chart(apps) { row in
                            BarMark(x: .value("Minutes", row.seconds / 60), y: .value("App", row.name))
                                .annotation(position: .trailing) {
                                    Text(Format.duration(row.seconds)).font(.caption).foregroundStyle(.secondary)
                                }
                        }
                        .chartXAxisLabel("Minutes")
                        .frame(height: CGFloat(apps.count) * 34 + 30)
                        .padding(.top, 6)
                    }
                }

                let sites = Array(store.siteUsageToday.prefix(10))
                GroupBox("Websites") {
                    if sites.isEmpty {
                        EmptyNote("No browser activity recorded yet.")
                    } else {
                        VStack(spacing: 6) {
                            ForEach(sites) { row in
                                HStack {
                                    Text(row.name)
                                    Spacer()
                                    Text(Format.duration(row.seconds)).monospacedDigit().foregroundStyle(.secondary)
                                }
                            }
                        }
                        .padding(.top, 6)
                    }
                }
            }
            .padding(20)
        }
        .onAppear { permissions.refresh() }
    }
}

struct StatTile: View {
    let title: String
    let value: String

    var body: some View {
        VStack(alignment: .leading, spacing: 4) {
            Text(title).font(.caption).foregroundStyle(.secondary)
            Text(value).font(.title2.weight(.semibold)).monospacedDigit()
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(12)
        .background(.quaternary.opacity(0.5), in: RoundedRectangle(cornerRadius: 10))
    }
}

struct EmptyNote: View {
    let text: String
    init(_ text: String) { self.text = text }

    var body: some View {
        Text(text)
            .foregroundStyle(.secondary)
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(.vertical, 8)
    }
}
