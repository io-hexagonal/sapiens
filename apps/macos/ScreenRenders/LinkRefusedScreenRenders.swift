// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI
import XCTest

@MainActor
final class LinkRefusedScreenRenders: XCTestCase {
    private func render(_ refusal: LinkRefusal, earlierInvitation: Invitation?, named name: String) throws {
        try ScreenRendering.render(SessionWindow(screen: .linkRefused(refusal, earlierInvitation: earlierInvitation),
                                                 readiness: PreviewFixtures.readiness, coverage: PreviewFixtures.coverageBeforeTheFirstSecond),
                                   named: name)
    }

    func testEveryReasonALinkIsRefused() throws {
        for refusal in PreviewFixtures.refusals {
            try render(refusal, earlierInvitation: nil, named: "link-refused-\(refusal.reason.rawValue)")
        }
    }

    func testARefusedLinkAfterAnInvitation() throws {
        try render(PreviewFixtures.refusals[1], earlierInvitation: PreviewFixtures.invitation(),
                   named: "link-refused-with-an-earlier-invitation")
    }
}
