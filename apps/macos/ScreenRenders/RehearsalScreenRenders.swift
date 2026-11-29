// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI
import XCTest

@MainActor
final class RehearsalScreenRenders: XCTestCase {
    private static let secondsAlreadyRehearsed: TimeInterval = 200

    private func render(_ invitation: Invitation?, coverage: LiveCoverage, named name: String) throws {
        let startedAt = Date().addingTimeInterval(-Self.secondsAlreadyRehearsed)
        try ScreenRendering.render(SessionWindow(screen: .rehearsal(invitation, startedAt: startedAt), readiness: PreviewFixtures.readiness,
                                                 coverage: coverage),
                                   named: name)
    }

    func testRehearsalWithEverythingCovered() throws {
        try render(PreviewFixtures.invitation(level: .full), coverage: PreviewFixtures.coverageAtTheDesk, named: "rehearsal")
    }

    func testRehearsalWithASecondDisplay() throws {
        try render(PreviewFixtures.invitation(level: .full), coverage: PreviewFixtures.coverageWithASecondDisplayInARehearsal,
                   named: "rehearsal-with-a-second-display")
    }

    func testRehearsalWithNoInvitation() throws {
        try render(nil, coverage: PreviewFixtures.coverageAtTheDeskWithNoInvitation, named: "rehearsal-with-no-invitation")
    }

    func testRehearsalBeforeTheFirstSecond() throws {
        try render(PreviewFixtures.invitation(), coverage: PreviewFixtures.coverageBeforeTheFirstSecond,
                   named: "rehearsal-before-the-first-second")
    }
}
