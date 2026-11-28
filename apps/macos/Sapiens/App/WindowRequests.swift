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
        NSApp.windows.first { $0.identifier?.rawValue.hasPrefix(Self.idOfTheSessionWindow) ?? false }?.makeKeyAndOrderFront(nil)
    }
}
