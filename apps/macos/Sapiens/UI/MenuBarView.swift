// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

/// The popover under the menu bar icon: status, clock in / out, shortcuts.
struct MenuBarView: View {
    @Environment(TrackingEngine.self) private var engine
    @Environment(ActivityStore.self) private var store
    @Environment(\.openWindow) private var openWindow

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack {
                Circle()
                    .fill(engine.isTracking ? Color.red : Color.secondary)
                    .frame(width: 9, height: 9)
                Text(engine.isTracking ? "Tracking is on" : "Tracking is off")
                    .font(.headline)
            }

            TimelineView(.periodic(from: .now, by: 1)) { _ in
                Text("Today: \(Format.duration(store.trackedToday))")
                    .monospacedDigit()
                    .foregroundStyle(.secondary)
            }

            Button(engine.isTracking ? "Clock out" : "Clock in") { engine.toggle() }
                .buttonStyle(.borderedProminent)
                .tint(engine.isTracking ? .red : .accentColor)
                .controlSize(.large)
                .frame(maxWidth: .infinity)

            Divider()

            Button("Open dashboard") {
                openWindow(id: "dashboard")
                NSApp.activate(ignoringOtherApps: true)
            }
            Button("Quit Sapiens") { NSApp.terminate(nil) }
        }
        .buttonStyle(.link)
        .padding(16)
        .frame(width: 240, alignment: .leading)
    }
}
