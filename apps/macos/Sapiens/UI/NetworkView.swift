// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

/// Network connections per app today, plus install / remove for the network extension.
struct NetworkView: View {
    @Environment(NetworkCollector.self) private var network
    @Environment(ActivityStore.self) private var store

    private var today: [NetworkConnection] {
        let start = Calendar.current.startOfDay(for: Date())
        return store.networkConnections.filter { $0.lastSeen >= start }.sorted { $0.lastSeen > $1.lastSeen }
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            HStack(spacing: 10) {
                Circle()
                    .fill(network.state == .receiving ? Color.green : Color.secondary)
                    .frame(width: 8, height: 8)
                Text(network.state.label)
                Spacer()
                switch network.state {
                case .installed, .receiving:
                    Button("Remove network extension") { network.remove() }
                default:
                    Button("Install network extension…") { network.install() }
                }
            }
            .padding(12)

            let rows = today
            if rows.isEmpty {
                ContentUnavailableView("No network connections recorded today", systemImage: "network",
                                       description: Text("Install the network extension, approve it in System Settings, then clock in. Only the app, destination and port are recorded, never the content."))
            } else {
                Table(rows) {
                    TableColumn("Application") { Text($0.appName).lineLimit(1) }
                        .width(min: 120, ideal: 170)
                    TableColumn("Destination") { Text($0.host).lineLimit(1) }
                    TableColumn("Port") { Text($0.port).monospacedDigit() }
                        .width(60)
                    TableColumn("Direction") { Text($0.direction == "in" ? "Incoming" : "Outgoing") }
                        .width(80)
                    TableColumn("Type") { Text($0.transport) }
                        .width(50)
                    TableColumn("Connections") { Text("\($0.count)").monospacedDigit() }
                        .width(90)
                    TableColumn("Last seen") { Text(Format.time($0.lastSeen)).monospacedDigit() }
                        .width(90)
                }
            }
        }
        .onAppear { network.refreshState() }
    }
}
