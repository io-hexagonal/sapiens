// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI
import XCTest

@MainActor
final class RehearsalScreenRenders: XCTestCase {
    private func render(_ invitation: Invitation?, named name: String) throws {
        try ScreenRendering.render(SessionWindow(screen: .rehearsal(invitation, startedAt: PreviewFixtures.startedAt),
                                                 readiness: PreviewFixtures.readiness, live: PreviewFixtures.live),
                                   named: name)
    }

    func testRehearsal() throws {
        try render(PreviewFixtures.invitation(), named: "rehearsal")
        try render(nil, named: "rehearsal-with-no-invitation")
    }
}
