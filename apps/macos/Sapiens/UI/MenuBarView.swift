// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct MenuBarView: View {
    @Environment(SessionEngine.self) private var engine
    @Environment(ActivityStore.self) private var store
    @Environment(\.openWindow) private var openWindow

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack {
                Circle()
                    .fill(engine.isSessionRunning ? Color.red : Color.secondary)
                    .frame(width: 9, height: 9)
                Text(engine.isSessionRunning ? "A session is running" : "No session is running")
                    .font(.headline)
            }

            TimelineView(.periodic(from: .now, by: 1)) { _ in
                Text("In session today: \(Format.duration(store.timeInSessionToday))")
                    .monospacedDigit()
                    .foregroundStyle(.secondary)
            }

            Button(engine.isSessionRunning ? "End session" : "Start session") { engine.beginOrEndSession() }
                .buttonStyle(.borderedProminent)
                .tint(engine.isSessionRunning ? .red : .accentColor)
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
