// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI
import XCTest

@MainActor
final class NoInvitationScreenRenders: XCTestCase {
    private let outside = ReadinessFacts(isInTheApplicationsFolder: false)

    private func window(failure: SessionEngine.Failure? = nil, readiness: ReadinessFacts = PreviewFixtures.readiness,
                        moving: MoveToApplications.Progress = .notStarted) -> some View {
        SessionWindow(screen: .noInvitation(failure: failure), readiness: readiness, coverage: PreviewFixtures.coverageBeforeTheFirstSecond,
                      moving: moving)
    }

    func testNoInvitation() throws {
        try ScreenRendering.render(window(), named: "no-invitation")
    }

    func testNoInvitationOutsideTheApplicationsFolder() throws {
        try ScreenRendering.render(window(readiness: outside), named: "no-invitation-outside-applications")
        try ScreenRendering.render(window(readiness: ReadinessFacts(isInAReadOnlyPlace: true)), named: "no-invitation-on-a-disk-image")
        try ScreenRendering.render(window(readiness: outside, moving: .moving), named: "no-invitation-moving")
        try ScreenRendering.render(window(readiness: outside, moving: .failed(.notPermitted(reason: "NSCocoaErrorDomain 513"))),
                                   named: "no-invitation-move-not-permitted")
        try ScreenRendering.render(window(readiness: outside, moving: .movedButNotReopened), named: "no-invitation-moved-but-not-reopened")
    }

    func testReplacingAnOlderSapiensInApplications() throws {
        try ScreenRendering.render(ReplaceInApplicationsConfirmation(
            whatIsReplaced: "Applications already has Sapiens 0.1 (4). This copy, 0.1 (5), will take its place.", replace: {}, keep: {}),
                                   named: "move-to-applications-replace-confirmation")
    }

    func testNoInvitationAfterARehearsalEndedWithoutAReport() throws {
        try ScreenRendering.render(window(failure: PreviewFixtures.rehearsalEndedWithoutReport),
                                   named: "no-invitation-rehearsal-ended-without-report")
    }
}
