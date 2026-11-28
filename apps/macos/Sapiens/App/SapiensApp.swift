// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

/// Entry point: a dashboard window plus a menu bar item that is always visible,
/// so the person being tracked can always see whether tracking is on.
@main
struct SapiensApp: App {
    @State private var engine = TrackingEngine()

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
            Image(systemName: engine.isTracking ? "record.circle.fill" : "clock")
        }
        .menuBarExtraStyle(.window)
    }
}
