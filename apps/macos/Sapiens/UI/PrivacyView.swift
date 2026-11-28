// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

/// The disclosure shown to the person being tracked, plus the permissions the app needs.
struct PrivacyView: View {
    @Environment(Permissions.self) private var permissions
    @Environment(TrackingSettings.self) private var settings

    private var disclosures: [(String, String)] {
        [
            ("Applications you open and use", "Yes"),
            ("Websites and URLs you visit", "Yes"),
            ("Active window titles", "Yes"),
            ("Time spent in each application", "Yes"),
            ("Mouse activity", "Yes (counts only)"),
            ("Keyboard activity", "Yes (counts only, never what you type)"),
            ("Idle time", "Yes"),
            ("Screenshots of your desktop", "Yes"),
            ("Screenshots of multiple monitors", "Yes"),
            ("Continuous screen recordings", settings.recordingEnabled ? "On" : "Off (configurable)"),
            ("Microphone and camera usage status", "Yes (on/off and which app uses the microphone; no audio or video)"),
            ("Audio playback status", "Yes (which app is playing sound and for how long; no audio)"),
            ("Running apps: windows on screen, processor use, audio status", "Yes (to judge which apps are in use; kept in memory only)"),
            ("Network connections made by each app", "If the network extension is installed (destinations only, no content)"),
        ]
    }

    var body: some View {
        Form {
            Section("Tracked while you are clocked in") {
                ForEach(disclosures, id: \.0) { item in
                    LabeledContent(item.0, value: item.1)
                }
            }

            Section("Permissions") {
                PermissionRow(title: "Accessibility", detail: "Window titles and browser URLs",
                              granted: permissions.accessibility) { permissions.requestAccessibility() }
                PermissionRow(title: "Screen Recording", detail: "Screenshots and screen recordings",
                              granted: permissions.screenRecording) { permissions.requestScreenRecording() }
                Button("Check again") { permissions.refresh() }
            }
        }
        .formStyle(.grouped)
        .onAppear { permissions.refresh() }
    }
}

private struct PermissionRow: View {
    let title: String
    let detail: String
    let granted: Bool
    let request: () -> Void

    var body: some View {
        HStack {
            VStack(alignment: .leading) {
                Text(title)
                Text(detail).font(.caption).foregroundStyle(.secondary)
            }
            Spacer()
            if granted {
                Label("Granted", systemImage: "checkmark.circle.fill").foregroundStyle(.green)
            } else {
                Button("Grant…", action: request)
            }
        }
    }
}
