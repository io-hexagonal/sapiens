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
        MenuBarGlyphState(coverage: objects.observation.coverage, isSessionRunning: objects.engine.isSessionRunning)
    }

    var body: some Scene {
        Window("Sapiens", id: WindowRequests.idOfTheSessionWindow) {
            SessionWindow(screen: screen, readiness: objects.readiness.facts, coverage: objects.observation.coverage,
                          moving: objects.move.progress, sending: objects.engine.reportSending)
                .environment(objects.engine)
                .environment(objects.sessionEndAsking)
                .environment(objects.reportNotSavedAsking)
                .environment(objects.readiness)
                .environment(objects.actions)
                .environment(objects.removal)
                .environment(objects.move)
        }
        .windowResizability(.contentSize)
        .restorationBehavior(.disabled)
        .windowBackgroundDragBehavior(.enabled)
        .defaultLaunchBehavior(.presented)
        .defaultWindowPlacement { _, _ in WindowPlacement(.center) }
        .commands {
            CommandGroup(after: .appInfo) {
                Button(AppMenuWording.removeFromThisMac) {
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
                Button(AppMenuWording.readHowItWorks) { objects.actions.open(.howItWorks) }
            }
        }

        MenuBarExtra {
            SessionPanel(screen: screen, coverage: objects.observation.coverage)
                .environment(objects.sessionEndAsking)
                .environment(objects.actions)
        } label: {
            MenuBarLabel(state: glyph)
                .opensTheSessionWindow(on: objects.windowRequests, activating: objects.actions.activate)
        }
        .menuBarExtraStyle(.window)
    }
}
