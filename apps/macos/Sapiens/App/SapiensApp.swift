// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

@main
struct SapiensApp: App {
    @State private var engine = SessionEngine()

    var body: some Scene {
        Window("Sapiens", id: "dashboard") {
            DashboardView()
                .environment(engine)
                .environment(engine.store)
                .environment(engine.settings)
                .environment(engine.permissions)
                .environment(engine.network)
                .environment(engine.evidence)
        }
        .defaultSize(width: 980, height: 660)

        MenuBarExtra {
            MenuBarView()
                .environment(engine)
                .environment(engine.store)
        } label: {
            Image(systemName: engine.isSessionRunning ? "record.circle.fill" : "circle")
        }
        .menuBarExtraStyle(.window)
    }
}
