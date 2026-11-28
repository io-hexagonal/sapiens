// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI
import XCTest

@MainActor
final class RehearsalScreenRenders: XCTestCase {
    private static let secondsAlreadyRehearsed: TimeInterval = 200

    private func render(_ invitation: Invitation?, live: LiveEvidence, named name: String) throws {
        let startedAt = Date().addingTimeInterval(-Self.secondsAlreadyRehearsed)
        try ScreenRendering.render(SessionWindow(screen: .rehearsal(invitation, startedAt: startedAt), readiness: PreviewFixtures.readiness,
                                                 live: live),
                                   named: name)
    }

    func testRehearsalAtTheDesk() throws {
        try render(PreviewFixtures.invitation(level: .full), live: PreviewFixtures.liveAtTheDesk, named: "rehearsal")
    }

    func testRehearsalWithAHiddenAssistant() throws {
        try render(PreviewFixtures.invitation(level: .full), live: PreviewFixtures.liveWithAHiddenAssistant,
                   named: "rehearsal-with-a-hidden-assistant")
    }

    func testRehearsalWithNoInvitation() throws {
        try render(nil, live: PreviewFixtures.liveAtTheDeskWithNoInvitation, named: "rehearsal-with-no-invitation")
    }

    func testRehearsalBeforeTheFirstApps() throws {
        try render(PreviewFixtures.invitation(), live: PreviewFixtures.live, named: "rehearsal-before-the-first-apps")
    }

    func testTheOtherAppsShown() throws {
        let list = LiveEvidenceList(evidence: LiveEvidenceWording(PreviewFixtures.liveAtTheDesk), isShowingTheOtherApps: true)
            .frame(width: Width.invitationFlow - 2 * Spacing.windowSides)
        try ScreenRendering.render(OnGlass(depth: .deep) { list }, named: "live-evidence-with-the-other-apps-shown")
    }
}
