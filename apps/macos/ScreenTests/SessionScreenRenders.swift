// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI
import XCTest

@MainActor
final class SessionScreenRenders: XCTestCase {
    private func render(_ invitation: Invitation, hasALinkSetAside: Bool, coverage: LiveCoverage, named name: String) throws {
        let screen = Screen.session(invitation, startedAt: PreviewFixtures.startedAt, endsAt: PreviewFixtures.endsAt,
                                    hasALinkSetAside: hasALinkSetAside)
        try ScreenRendering.render(SessionWindow(screen: screen, readiness: PreviewFixtures.readiness, coverage: coverage), named: name)
    }

    func testSessionWhenASecondDisplayIsPluggedIn() throws {
        try render(PreviewFixtures.invitation(), hasALinkSetAside: false, coverage: PreviewFixtures.coverageWhenASecondDisplayIsPluggedIn,
                   named: "session")
    }

    func testSessionWithEverythingCovered() throws {
        try render(PreviewFixtures.invitation(level: .full), hasALinkSetAside: false, coverage: PreviewFixtures.coverageOfAFullSession,
                   named: "session-with-everything-covered")
    }

    func testSessionWithALinkSetAside() throws {
        try render(PreviewFixtures.invitation(), hasALinkSetAside: true, coverage: PreviewFixtures.coverageWhenASecondDisplayIsPluggedIn,
                   named: "session-with-a-link-set-aside")
    }

    func testTheConfirmations() throws {
        try ScreenRendering.render(EndSessionConfirmation(occasion: .endingNow, endTheSession: {}, keepTheSession: {}),
                                   named: "session-end-confirmation")
        try ScreenRendering.render(EndSessionConfirmation(occasion: .quitting, endTheSession: {}, keepTheSession: {}),
                                   named: "session-quit-confirmation")
    }
}
