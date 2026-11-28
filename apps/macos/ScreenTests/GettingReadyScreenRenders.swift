// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI
import XCTest

@MainActor
final class GettingReadyScreenRenders: XCTestCase {
    private func render(_ invitation: Invitation, failure: SessionEngine.Failure? = nil, named name: String) throws {
        try ScreenRendering.render(SessionWindow(screen: .gettingReady(invitation, failure: failure),
                                                 readiness: PreviewFixtures.readiness, live: PreviewFixtures.live),
                                   named: name)
    }

    func testGettingReady() throws {
        try render(PreviewFixtures.invitation(level: .standard), named: "getting-ready-standard")
        try render(PreviewFixtures.invitation(level: .full), named: "getting-ready-full")
    }

    func testGettingReadyAfterAFailure() throws {
        try render(PreviewFixtures.invitation(), failure: PreviewFixtures.sessionNotBegun, named: "getting-ready-session-not-begun")
        try render(PreviewFixtures.invitation(), failure: .sessionEndedWithoutReport(reason: PreviewFixtures.rehearsalEndedWithoutReport.reason),
                   named: "getting-ready-session-ended-without-report")
        try render(PreviewFixtures.invitation(), failure: PreviewFixtures.rehearsalEndedWithoutReport,
                   named: "getting-ready-rehearsal-ended-without-report")
    }
}
