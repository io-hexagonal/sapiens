// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct PrivacyView: View {
    @Environment(Permissions.self) private var permissions

    private static let disclosures: [(String, String)] = [
        ("Which application is in use, and when", "Yes (by name only, never what a window shows)"),
        ("Mouse activity", "Yes (counts only)"),
        ("Keyboard activity", "Yes (counts only, never what you type)"),
        ("Idle time", "Yes"),
        ("Microphone and camera usage status", "Yes (on/off and which app uses the microphone; no audio or video)"),
        ("Audio playback status", "Yes (which app is playing sound and for how long; no audio)"),
        ("Running apps: windows on screen, processor use, audio status", "Yes (to judge which apps are in use; kept in memory while the session runs, then written into its report)"),
        ("Network connections made by each app", "If the network extension is installed (destinations only, no content)"),
    ]

    var body: some View {
        Form {
            Section("Observed while a session is running") {
                ForEach(Self.disclosures, id: \.0) { item in
                    LabeledContent(item.0, value: item.1)
                }
            }

            Section("Permissions") {
                PermissionRow(title: "Accessibility", detail: "Which app has keyboard focus",
                              granted: permissions.accessibility) { permissions.requestAccessibility() }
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
