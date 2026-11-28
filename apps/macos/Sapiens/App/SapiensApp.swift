// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

@main
struct SapiensApp: App {
    @State private var engine: SessionEngine
    private let observation: MacObservation

    init() {
        let session = CoreSession()
        let observation = MacObservation(session: session)
        self.observation = observation
        _engine = State(initialValue: SessionEngine(session: session, observation: observation,
                                                    networkCollection: observation.network,
                                                    reports: ReportFiles(directory: ActivityStore.directory),
                                                    heldInvitation: HeldInvitation()))
    }

    var body: some Scene {
        Window("Sapiens", id: "dashboard") {
            DashboardView()
                .environment(engine)
                .environment(observation.store)
                .environment(observation.settings)
                .environment(observation.permissions)
                .environment(observation.network)
                .environment(observation.activity)
                .environment(observation.evidence)
                .onOpenURL { engine.receive(link: $0) }
        }
        .defaultSize(width: 980, height: 660)

        MenuBarExtra {
            MenuBarView()
                .environment(engine)
                .environment(observation.store)
        } label: {
            Image(systemName: engine.isSessionRunning ? "record.circle.fill" : "circle")
        }
        .menuBarExtraStyle(.window)
    }
}
