// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct NetworkView: View {
    @Environment(ActivityStore.self) private var store

    private var today: [NetworkConnection] {
        let start = Calendar.current.startOfDay(for: Date())
        return store.networkConnections.filter { $0.lastSeen >= start }.sorted { $0.lastSeen > $1.lastSeen }
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            let rows = today
            if rows.isEmpty {
                ContentUnavailableView("No network connections recorded today", systemImage: "network",
                                       description: Text("Set up the network observer while getting ready, then start a session. Only the app, destination and port are recorded, never the content."))
            } else {
                Table(rows) {
                    TableColumn("Application") { Text($0.appName).lineLimit(1) }
                        .width(min: 120, ideal: 170)
                    TableColumn("Destination") { Text($0.host).lineLimit(1) }
                    TableColumn("Port") { Text($0.port).monospacedDigit() }
                        .width(60)
                    TableColumn("Direction") { Text($0.direction == ConnectionDirection.incoming.rawValue ? "Incoming" : "Outgoing") }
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
    }
}
