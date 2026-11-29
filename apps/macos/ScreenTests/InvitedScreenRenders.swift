// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI
import XCTest

@MainActor
final class InvitedScreenRenders: XCTestCase {
    private func window(_ invitation: Invitation) -> some View {
        SessionWindow(screen: .invited(invitation), readiness: PreviewFixtures.readiness, coverage: PreviewFixtures.coverageBeforeTheFirstSecond)
    }

    func testInvitedAtTheStandardLevel() throws {
        try ScreenRendering.render(window(PreviewFixtures.invitation(level: .standard)), named: "invited-standard")
    }

    func testInvitedAtTheFullLevel() throws {
        try ScreenRendering.render(window(PreviewFixtures.invitation(level: .full, policy: .allowedIfDisclosed)), named: "invited-full")
    }

    func testInvitedWithNoLogo() throws {
        try ScreenRendering.render(window(PreviewFixtures.invitation(hasALogo: false)), named: "invited-no-logo")
    }

    func testDeclining() throws {
        try ScreenRendering.render(DecliningSheet(invitation: PreviewFixtures.invitation()), named: "invited-declining-sheet")
    }
}
