// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct StatusLabel: View {
    enum Kind: Equatable {
        case finding(FindingLevel), nothingFound, notCovered, live
    }

    private static let shareOfMarbleInAUseBorder = 0.30
    private static let shareOfEmberInACloserLookBorder = 0.55
    private static let shareOfEmberInANotCoveredBorder = 0.60
    private static let shareOfEmberInTheLiveHalo = 0.25

    let kind: Kind
    let words: String

    var body: some View {
        HStack(spacing: Spacing.betweenALabelsDotAndText) {
            dot
            Text(verbatim: words)
        }
        .textStyle(.label)
        .foregroundStyle(textColour)
        .padding(.vertical, LabelPadding.vertical)
        .padding(.horizontal, LabelPadding.horizontal)
        .background { Capsule().fill(fill) }
        .overlay { border }
        .fixedSize()
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(words)
    }

    private var textColour: AnyShapeStyle {
        switch kind {
        case .finding(.aiUse), .live: AnyShapeStyle(Palette.onGlass)
        case .finding(.suspected), .notCovered: AnyShapeStyle(Palette.ember)
        case .finding(.hiddenAssistant): AnyShapeStyle(Palette.onMarble)
        case .nothingFound: AnyShapeStyle(Palette.onGlassSecondary)
        }
    }

    private var fill: Color {
        kind == .finding(.hiddenAssistant) ? Palette.ember : .clear
    }

    @ViewBuilder private var border: some View {
        switch kind {
        case .finding(.aiUse):
            Capsule().strokeBorder(Palette.marble.opacity(Self.shareOfMarbleInAUseBorder), lineWidth: MarkSize.hairline)
        case .finding(.suspected):
            Capsule().strokeBorder(Palette.ember.opacity(Self.shareOfEmberInACloserLookBorder), lineWidth: MarkSize.hairline)
        case .finding(.hiddenAssistant):
            Capsule().strokeBorder(Palette.ember, lineWidth: MarkSize.hairline)
        case .notCovered:
            Capsule().strokeBorder(Palette.ember.opacity(Self.shareOfEmberInANotCoveredBorder),
                                   style: StrokeStyle(lineWidth: MarkSize.hairline, dash: MarkSize.dash))
        case .nothingFound, .live:
            Capsule().strokeBorder(Palette.glassLine, lineWidth: MarkSize.hairline)
        }
    }

    @ViewBuilder private var dot: some View {
        switch kind {
        case .notCovered:
            Circle()
                .strokeBorder(style: StrokeStyle(lineWidth: MarkSize.stroke, dash: MarkSize.dash))
                .frame(width: MarkSize.hollowDot, height: MarkSize.hollowDot)
        case .live:
            Circle()
                .fill(Palette.ember)
                .frame(width: MarkSize.labelDot, height: MarkSize.labelDot)
                .background {
                    Circle()
                        .fill(Palette.ember.opacity(Self.shareOfEmberInTheLiveHalo))
                        .padding(-MarkSize.liveHalo)
                }
        case .finding, .nothingFound:
            Circle().frame(width: MarkSize.labelDot, height: MarkSize.labelDot)
        }
    }
}

#if DEBUG
#Preview {
    OnGlass(depth: .deep) {
        VStack(alignment: .leading, spacing: Spacing.betweenRows) {
            StatusLabel(kind: .nothingFound, words: "Nothing found")
            StatusLabel(kind: .finding(.aiUse), words: "Uses AI services")
            StatusLabel(kind: .finding(.suspected), words: "Worth a closer look")
            StatusLabel(kind: .finding(.hiddenAssistant), words: "Likely hidden AI assistant")
            StatusLabel(kind: .notCovered, words: "Not covered")
            StatusLabel(kind: .live, words: "Session running")
        }
    }
}
#endif
