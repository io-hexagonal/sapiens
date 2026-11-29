// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI
import XCTest

@MainActor
final class NoInvitationScreenRenders: XCTestCase {
    private func window(failure: SessionEngine.Failure? = nil, readiness: ReadinessFacts = PreviewFixtures.readiness) -> some View {
        SessionWindow(screen: .noInvitation(failure: failure), readiness: readiness, coverage: PreviewFixtures.coverageBeforeTheFirstSecond)
    }

    func testNoInvitation() throws {
        try ScreenRendering.render(window(), named: "no-invitation")
    }

    func testNoInvitationOutsideTheApplicationsFolder() throws {
        try ScreenRendering.render(window(readiness: ReadinessFacts(isInTheApplicationsFolder: false)),
                                   named: "no-invitation-outside-applications")
    }

    func testNoInvitationAfterARehearsalEndedWithoutAReport() throws {
        try ScreenRendering.render(window(failure: PreviewFixtures.rehearsalEndedWithoutReport),
                                   named: "no-invitation-rehearsal-ended-without-report")
    }
}
