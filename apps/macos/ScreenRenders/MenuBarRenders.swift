// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI
import XCTest

@MainActor
final class MenuBarRenders: XCTestCase {
    private let session = Screen.session(PreviewFixtures.invitation(), startedAt: PreviewFixtures.startedAt, endsAt: PreviewFixtures.endsAt,
                                         hasALinkSetAside: false)

    func testEveryGlyph() throws {
        let glyphs = HStack(spacing: Spacing.windowSides) {
            MenuBarLabel(state: .noSession).foregroundStyle(Palette.onGlass)
            MenuBarLabel(state: .sessionRunning).foregroundStyle(Palette.onGlass)
            MenuBarLabel(state: .needsYou)
        }
        try ScreenRendering.render(OnGlass { glyphs }, named: "menu-bar-glyphs")
    }

    func testThePanelOutsideASession() throws {
        try ScreenRendering.render(SessionPanel(screen: .noInvitation(failure: nil), coverage: PreviewFixtures.coverageBeforeTheFirstSecond), named: "menu-bar-panel")
        try ScreenRendering.render(SessionPanel(screen: .gettingReady(PreviewFixtures.invitation(), failure: nil), coverage: PreviewFixtures.coverageBeforeTheFirstSecond),
                                   named: "menu-bar-panel-getting-ready")
        let concluded = try XCTUnwrap(PreviewFixtures.concluded(under: PreviewFixtures.invitation(), isRehearsal: false))
        try ScreenRendering.render(SessionPanel(screen: .report(ReportTheCandidateSees(of: concluded), reportFile: PreviewFixtures.reportFile, failure: nil,
                                                                hasALinkSetAside: false, sending: .notAskedFor),
                                                coverage: PreviewFixtures.coverageBeforeTheFirstSecond),
                                   named: "menu-bar-panel-report")
    }

    func testThePanelDuringASession() throws {
        try ScreenRendering.render(SessionPanel(screen: session, coverage: PreviewFixtures.coverageWhenASecondDisplayIsPluggedIn),
                                   named: "menu-bar-panel-session")
        try ScreenRendering.render(SessionPanel(screen: session, coverage: PreviewFixtures.coverageWhenASecondDisplayIsPluggedIn,
                                                isConfirmingTheEnd: true),
                                   named: "menu-bar-panel-session-ending")
        let sessionWithALinkSetAside = Screen.session(PreviewFixtures.invitation(), startedAt: PreviewFixtures.startedAt,
                                                      endsAt: PreviewFixtures.endsAt, hasALinkSetAside: true)
        try ScreenRendering.render(SessionPanel(screen: sessionWithALinkSetAside, coverage: PreviewFixtures.coverageWhenASecondDisplayIsPluggedIn),
                                   named: "menu-bar-panel-session-with-a-link-set-aside")
    }

    func testThePanelDuringARehearsal() throws {
        try ScreenRendering.render(SessionPanel(screen: .rehearsal(PreviewFixtures.invitation(level: .full), startedAt: PreviewFixtures.startedAt),
                                                coverage: PreviewFixtures.coverageAtTheDesk),
                                   named: "menu-bar-panel-rehearsal")
    }
}
