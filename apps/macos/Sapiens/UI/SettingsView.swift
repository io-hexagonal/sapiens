// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

/// Tracking options and data management.
struct SettingsView: View {
    @Environment(TrackingSettings.self) private var settings
    @Environment(ActivityStore.self) private var store
    @State private var confirmingClear = false

    var body: some View {
        @Bindable var settings = settings
        Form {
            Section {
                Picker("Screenshot every", selection: $settings.screenshotInterval) {
                    Text("30 seconds").tag(30.0)
                    Text("1 minute").tag(60.0)
                    Text("5 minutes").tag(300.0)
                    Text("10 minutes").tag(600.0)
                }
                Toggle("Also screenshot on app or window change and after typing", isOn: $settings.eventScreenshots)
                Picker("Count as idle after", selection: $settings.idleThreshold) {
                    Text("30 seconds").tag(30.0)
                    Text("2 minutes").tag(120.0)
                    Text("5 minutes").tag(300.0)
                    Text("10 minutes").tag(600.0)
                }
                Toggle("Continuous screen recording", isOn: $settings.recordingEnabled)
            } header: {
                Text("Tracking")
            } footer: {
                Text("Screenshot interval and screen recording apply from the next clock-in.")
            }

            Section("Data") {
                LabeledContent("Stored on this Mac", value: ActivityStore.directory.path)
                Button("Show in Finder") { NSWorkspace.shared.open(ActivityStore.directory) }
                Button("Delete all captured data…", role: .destructive) { confirmingClear = true }
            }
        }
        .formStyle(.grouped)
        .confirmationDialog("Delete all captured data?", isPresented: $confirmingClear) {
            Button("Delete everything", role: .destructive) { store.clearAll() }
        } message: {
            Text("This removes all activity, screenshots and recordings from this Mac.")
        }
    }
}
