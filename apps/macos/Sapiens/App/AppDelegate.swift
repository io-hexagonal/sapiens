// SPDX-License-Identifier: AGPL-3.0-only
import AppKit

final class AppDelegate: NSObject, NSApplicationDelegate {
    let objects = AppObjects()

    func application(_ application: NSApplication, open urls: [URL]) {
        urls.forEach(objects.engine.receive(link:))
        objects.windowRequests.open()
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool {
        false
    }

    func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows: Bool) -> Bool {
        if !hasVisibleWindows { objects.windowRequests.open() }
        return true
    }
}
