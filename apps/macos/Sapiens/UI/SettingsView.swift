// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct SettingsView: View {
    @Environment(SessionSettings.self) private var settings
    @Environment(ActivityStore.self) private var store
    @State private var confirmingClear = false

    var body: some View {
        @Bindable var settings = settings
        Form {
            Section("Session") {
                Picker("Count as idle after", selection: $settings.secondsWithoutInputBeforeIdle) {
                    Text("30 seconds").tag(30.0)
                    Text("2 minutes").tag(120.0)
                    Text("5 minutes").tag(300.0)
                    Text("10 minutes").tag(600.0)
                }
            }

            Section("Data") {
                LabeledContent("Stored on this Mac", value: ActivityStore.directory.path)
                Button("Show in Finder") { NSWorkspace.shared.open(ActivityStore.directory) }
                Button("Delete all recorded data…", role: .destructive) { confirmingClear = true }
            }
        }
        .formStyle(.grouped)
        .confirmationDialog("Delete all recorded data?", isPresented: $confirmingClear) {
            Button("Delete everything", role: .destructive) { store.clearAll() }
        } message: {
            Text("This removes the record of every session from this Mac. Report files already saved stay in their folder until you delete them there.")
        }
    }
}
