// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct TimelineListView: View {
    @Environment(ActivityStore.self) private var store

    var body: some View {
        let segments = Array(store.todaySegments.reversed())
        if segments.isEmpty {
            ContentUnavailableView("Nothing recorded today", systemImage: "list.bullet.rectangle",
                                   description: Text("Start a session to collect data."))
        } else {
            Table(segments) {
                TableColumn("Start") { Text(Format.time($0.start)).monospacedDigit() }
                    .width(80)
                TableColumn("Duration") { Text(Format.duration($0.duration)).monospacedDigit() }
                    .width(80)
                TableColumn("Application") { segment in
                    Text(segment.appName).foregroundStyle(segment.kind == .idle ? .secondary : .primary)
                }
            }
        }
    }
}
