// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

private struct OpensTheSessionWindow: ViewModifier {
    let requests: WindowRequests
    let activate: () -> Void

    @Environment(\.openWindow) private var openWindow

    func body(content: Content) -> some View {
        content.onChange(of: requests.requestsToOpen) {
            openWindow(id: WindowRequests.idOfTheSessionWindow)
            activate()
        }
    }
}

extension View {
    func opensTheSessionWindow(on requests: WindowRequests, activating activate: @escaping () -> Void) -> some View {
        modifier(OpensTheSessionWindow(requests: requests, activate: activate))
    }
}
