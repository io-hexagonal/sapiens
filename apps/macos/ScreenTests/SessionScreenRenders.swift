// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI
import XCTest

@MainActor
final class SessionScreenRenders: XCTestCase {
    private func render(hasALinkSetAside: Bool, named name: String) throws {
        let screen = Screen.session(PreviewFixtures.invitation(), startedAt: PreviewFixtures.startedAt, endsAt: PreviewFixtures.endsAt,
                                    hasALinkSetAside: hasALinkSetAside)
        try ScreenRendering.render(SessionWindow(screen: screen, readiness: PreviewFixtures.readiness, live: PreviewFixtures.live),
                                   named: name)
    }

    func testSession() throws {
        try render(hasALinkSetAside: false, named: "session")
        try render(hasALinkSetAside: true, named: "session-with-a-link-set-aside")
    }

    func testTheConfirmations() throws {
        try ScreenRendering.render(EndSessionConfirmation(), named: "session-end-confirmation")
        try ScreenRendering.render(QuitConfirmation(endSessionAndQuit: {}, keepTheSession: {}), named: "session-quit-confirmation")
    }
}
