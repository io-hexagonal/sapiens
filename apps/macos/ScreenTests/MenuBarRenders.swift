// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI
import XCTest

@MainActor
final class MenuBarRenders: XCTestCase {
    func testEveryGlyph() throws {
        let glyphs = HStack(spacing: Spacing.windowSides) {
            MenuBarLabel(state: .noSession).foregroundStyle(Palette.onGlass)
            MenuBarLabel(state: .sessionRunning).foregroundStyle(Palette.onGlass)
            MenuBarLabel(state: .needsYou)
        }
        try ScreenRendering.render(OnGlass { glyphs }, named: "menu-bar-glyphs")
    }

    func testThePanel() throws {
        try ScreenRendering.render(SessionPanel(screen: .noInvitation(failure: nil), live: PreviewFixtures.live), named: "menu-bar-panel")
    }
}
