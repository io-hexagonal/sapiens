// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

@main
struct SapiensApp: App {
    @NSApplicationDelegateAdaptor(AppDelegate.self) private var delegate

    private var objects: AppObjects { delegate.objects }

    private var screen: Screen {
        Screen(state: objects.engine.state, failure: objects.engine.failure, reportFile: objects.engine.reportFile,
               linkSetAside: objects.engine.linkSetAside)
    }

    private var glyph: MenuBarGlyphState {
        let evidence = objects.observation.evidence
        return MenuBarGlyphState(notCoveredInTheFirstSecond: evidence.notCoveredInTheFirstSecond, notCoveredNow: evidence.notCovered,
                                 isSessionRunning: objects.engine.isSessionRunning)
    }

    var body: some Scene {
        Window("Sapiens", id: WindowRequests.idOfTheSessionWindow) {
            SessionWindow(screen: screen, readiness: objects.readiness.facts, live: objects.observation.evidence.live)
                .environment(objects.engine)
                .environment(objects.readiness)
                .environment(objects.actions)
                .environment(objects.removal)
        }
        .windowResizability(.contentSize)
        .restorationBehavior(.disabled)
        .windowBackgroundDragBehavior(.enabled)
        .defaultLaunchBehavior(.presented)
        .defaultWindowPlacement { _, _ in WindowPlacement(.center) }
        .commands {
            CommandGroup(after: .appInfo) {
                Button("Remove Sapiens from this Mac…") {
                    objects.windowRequests.open()
                    objects.removal.ask()
                }
                .disabled(objects.engine.isSessionRunning)
            }
            CommandGroup(replacing: .newItem) {}
            CommandGroup(after: .newItem) {
                Button("Show Reports in Finder", action: objects.actions.showReportsInFinder)
            }
            CommandGroup(replacing: .help) {
                Button("Read how it works") { objects.actions.open(.howItWorks) }
            }
        }

        Window("Sapiens, previous window", id: WindowRequests.idOfThePreviousWindow) {
            DashboardView()
                .environment(objects.engine)
                .environment(objects.observation.store)
                .environment(objects.observation.settings)
                .environment(objects.observation.permissions)
                .environment(objects.observation.network)
                .environment(objects.observation.activity)
                .environment(objects.observation.evidence)
        }
        .defaultSize(width: 980, height: 660)
        .defaultLaunchBehavior(.suppressed)
        .restorationBehavior(.disabled)

        MenuBarExtra {
            MenuBarView()
                .environment(objects.engine)
                .environment(objects.observation.store)
        } label: {
            MenuBarLabel(state: glyph)
                .opensTheSessionWindow(on: objects.windowRequests, activating: objects.actions.activate)
        }
        .menuBarExtraStyle(.window)
    }
}
