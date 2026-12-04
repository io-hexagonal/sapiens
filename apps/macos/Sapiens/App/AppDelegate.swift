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

    func applicationShouldTerminate(_ sender: NSApplication) -> NSApplication.TerminateReply {
        switch objects.quitting.reply(isTheMacLoggingOutOrShuttingDown: ReasonSapiensIsAskedToQuit.isTheMacLoggingOutOrShuttingDown,
                                      later: { quits in sender.reply(toApplicationShouldTerminate: quits) }) {
        case .now: .terminateNow
        case .later: .terminateLater
        }
    }

    func applicationWillTerminate(_ notification: Notification) {
        objects.engine.endSession()
    }

    func applicationDockMenu(_ sender: NSApplication) -> NSMenu? {
        let menu = NSMenu()
        if let endsAt = objects.engine.momentTheMinutesRunOut {
            menu.addItem(NSMenuItem(title: SessionWording.runningUntil(endsAt), action: nil, keyEquivalent: ""))
            menu.addItem(item(SessionEndWording.ask, action: #selector(askToEndTheSession)))
        } else {
            menu.addItem(item(AppMenuWording.open, action: #selector(openTheWindow)))
        }
        return menu
    }

    private func item(_ title: String, action: Selector) -> NSMenuItem {
        let item = NSMenuItem(title: title, action: action, keyEquivalent: "")
        item.target = self
        return item
    }

    @objc private func openTheWindow() {
        objects.windowRequests.open()
    }

    @objc private func askToEndTheSession() {
        objects.windowRequests.open()
        objects.sessionEndAsking.askToEndNow()
    }
}
