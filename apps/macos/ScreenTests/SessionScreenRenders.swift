// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI
import XCTest

@MainActor
final class SessionScreenRenders: XCTestCase {
    private func render(hasALinkSetAside: Bool, live: LiveEvidence, named name: String) throws {
        let screen = Screen.session(PreviewFixtures.invitation(), startedAt: PreviewFixtures.startedAt, endsAt: PreviewFixtures.endsAt,
                                    hasALinkSetAside: hasALinkSetAside)
        try ScreenRendering.render(SessionWindow(screen: screen, readiness: PreviewFixtures.readiness, live: live), named: name)
    }

    func testSessionWhenASecondDisplayIsPluggedIn() throws {
        try render(hasALinkSetAside: false, live: PreviewFixtures.liveWhenASecondDisplayIsPluggedIn, named: "session")
    }

    func testSessionWithALinkSetAside() throws {
        try render(hasALinkSetAside: true, live: PreviewFixtures.liveWhenASecondDisplayIsPluggedIn, named: "session-with-a-link-set-aside")
    }

    func testSessionBeforeTheFirstApps() throws {
        try render(hasALinkSetAside: false, live: PreviewFixtures.live, named: "session-before-the-first-apps")
    }

    func testTheConfirmations() throws {
        try ScreenRendering.render(EndSessionConfirmation(occasion: .endingNow, endTheSession: {}, keepTheSession: {}),
                                   named: "session-end-confirmation")
        try ScreenRendering.render(EndSessionConfirmation(occasion: .quitting, endTheSession: {}, keepTheSession: {}),
                                   named: "session-quit-confirmation")
    }
}
