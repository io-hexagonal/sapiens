// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

enum TextStyle {
    case display, title, findingName, evidence, body, bodyEmphasis, sub, reason, measure, small, label, heading, listItem

    private static let displayLetterSpacing: CGFloat = -0.28
    private static let extraLeadingOfEvidence: CGFloat = 4.5

    var font: Font {
        switch self {
        case .display: .system(size: 28, weight: .semibold, design: .serif)
        case .title: .system(size: 20, weight: .semibold, design: .serif)
        case .findingName: .system(size: 19, weight: .semibold, design: .serif)
        case .evidence: .system(size: 15.5, weight: .regular, design: .serif)
        case .body: .system(size: 14)
        case .bodyEmphasis: .system(size: 14, weight: .semibold)
        case .sub: .system(size: 14.5)
        case .reason: .system(size: 13)
        case .measure: .system(size: 13).monospacedDigit()
        case .small: .system(size: 12.5)
        case .label, .heading: .system(size: 12.5, weight: .semibold)
        case .listItem: .system(size: 13.5)
        }
    }

    var colour: AnyShapeStyle? {
        switch self {
        case .display, .title, .findingName, .evidence, .body, .bodyEmphasis, .listItem: AnyShapeStyle(Palette.onGlass)
        case .sub, .reason, .measure, .heading: AnyShapeStyle(Palette.onGlassSecondary)
        case .small: AnyShapeStyle(Palette.onGlassTertiary)
        case .label: nil
        }
    }

    var letterSpacing: CGFloat {
        self == .display ? Self.displayLetterSpacing : 0
    }

    var extraLeading: CGFloat {
        self == .evidence ? Self.extraLeadingOfEvidence : 0
    }
}

private struct StyledText: ViewModifier {
    let style: TextStyle

    func body(content: Content) -> some View {
        if let colour = style.colour {
            styled(content).foregroundStyle(colour)
        } else {
            styled(content)
        }
    }

    private func styled(_ content: Content) -> some View {
        content
            .font(style.font)
            .tracking(style.letterSpacing)
            .lineSpacing(style.extraLeading)
    }
}

extension View {
    func textStyle(_ style: TextStyle) -> some View {
        modifier(StyledText(style: style))
    }
}

extension Font {
    static func monogram(height: CGFloat) -> Font {
        .system(size: height, weight: .semibold)
    }
}
