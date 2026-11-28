// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct MenuBarLabel: View {
    let state: MenuBarGlyphState

    var body: some View {
        glyph.accessibilityLabel(spokenState)
    }

    @ViewBuilder private var glyph: some View {
        switch state {
        case .noSession: AssetCatalog.image("MenuBarGlyphIdle").renderingMode(.template)
        case .sessionRunning: AssetCatalog.image("MenuBarGlyph").renderingMode(.template)
        case .needsYou: AssetCatalog.image("MenuBarGlyphNeedsYou").renderingMode(.original)
        }
    }

    private var spokenState: String {
        switch state {
        case .noSession: "Sapiens: no session"
        case .sessionRunning: "Sapiens: session running"
        case .needsYou: "Sapiens: something new is not covered"
        }
    }
}

#if DEBUG
#Preview {
    OnGlass {
        HStack(spacing: Spacing.windowSides) {
            MenuBarLabel(state: .noSession)
            MenuBarLabel(state: .sessionRunning)
            MenuBarLabel(state: .needsYou)
        }
        .foregroundStyle(Palette.onGlass)
    }
}
#endif
