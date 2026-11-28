// SPDX-License-Identifier: AGPL-3.0-only
import AppKit
import Observation

@Observable
final class WindowRequests {
    static let idOfTheSessionWindow = "sapiens"
    static let idOfThePreviousWindow = "dashboard"

    private(set) var requestsToOpen = 0

    func open() {
        requestsToOpen += 1
        sessionWindow?.makeKeyAndOrderFront(nil)
    }

    func bringForwardWithoutTakingFocus() {
        if let sessionWindow, sessionWindow.isVisible { sessionWindow.orderFrontRegardless() }
        NSApp.requestUserAttention(.informationalRequest)
    }

    private var sessionWindow: NSWindow? {
        NSApp.windows.first { $0.identifier?.rawValue.hasPrefix(Self.idOfTheSessionWindow) ?? false }
    }
}
