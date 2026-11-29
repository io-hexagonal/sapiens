// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

enum Palette {
    private static let shareOfMarbleInSecondaryText = 0.62
    private static let shareOfMarbleInSecondaryTextUnderIncreasedContrast = 0.80
    private static let shareOfMarbleInTertiaryText = 0.38
    private static let shareOfMarbleInTertiaryTextUnderIncreasedContrast = 0.62
    private static let shareOfMarbleInAHairline = 0.10
    private static let shareOfMarbleInAHairlineUnderIncreasedContrast = 0.22
    private static let shareOfBlackInGlass = 0.80
    private static let shareOfBlackInDeepGlass = 0.90

    static let marble = Color(.sRGB, red: 0xF8 / 255, green: 0xEC / 255, blue: 0xE6 / 255)
    static let ember = Color(.sRGB, red: 0xF2 / 255, green: 0x70 / 255, blue: 0x2F / 255)
    static let onMarble = Color(.sRGB, red: 0x12 / 255, green: 0x0D / 255, blue: 0x0B / 255)

    static let onGlass = marble
    static let onGlassSecondary = MarbleOnGlass(share: shareOfMarbleInSecondaryText,
                                                shareUnderIncreasedContrast: shareOfMarbleInSecondaryTextUnderIncreasedContrast)
    static let onGlassTertiary = MarbleOnGlass(share: shareOfMarbleInTertiaryText,
                                               shareUnderIncreasedContrast: shareOfMarbleInTertiaryTextUnderIncreasedContrast)
    static let glassLine = MarbleOnGlass(share: shareOfMarbleInAHairline,
                                         shareUnderIncreasedContrast: shareOfMarbleInAHairlineUnderIncreasedContrast)

    static let glassFill = Color(.sRGB, red: 10 / 255, green: 8 / 255, blue: 7 / 255).opacity(shareOfBlackInGlass)
    static let deepGlassFill = Color(.sRGB, red: 7 / 255, green: 5 / 255, blue: 5 / 255).opacity(shareOfBlackInDeepGlass)
    static let glassUnderReducedTransparency = Color.black
}
