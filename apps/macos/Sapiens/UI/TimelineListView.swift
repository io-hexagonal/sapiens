// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

/// Every activity segment recorded today, newest first.
struct TimelineListView: View {
    @Environment(ActivityStore.self) private var store

    var body: some View {
        let segments = Array(store.todaySegments.reversed())
        if segments.isEmpty {
            ContentUnavailableView("Nothing recorded today", systemImage: "list.bullet.rectangle",
                                   description: Text("Clock in to start collecting data."))
        } else {
            Table(segments) {
                TableColumn("Start") { Text(Format.time($0.start)).monospacedDigit() }
                    .width(80)
                TableColumn("Duration") { Text(Format.duration($0.duration)).monospacedDigit() }
                    .width(80)
                TableColumn("Application") { segment in
                    Text(segment.appName).foregroundStyle(segment.kind == .idle ? .secondary : .primary)
                }
                .width(min: 100, ideal: 140)
                TableColumn("Window title") { Text($0.windowTitle).lineLimit(1) }
                TableColumn("URL") { Text($0.url ?? "").lineLimit(1).foregroundStyle(.secondary) }
            }
        }
    }
}
