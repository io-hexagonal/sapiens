// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct LiveLabel: View {
    private static let shareOfEmberInTheHalo = 0.25

    let words: String

    var body: some View {
        HStack(spacing: Spacing.betweenALabelsDotAndText) {
            Circle()
                .fill(Palette.ember)
                .frame(width: MarkSize.labelDot, height: MarkSize.labelDot)
                .background {
                    Circle()
                        .fill(Palette.ember.opacity(Self.shareOfEmberInTheHalo))
                        .padding(-MarkSize.liveHalo)
                }
            Text(verbatim: words)
        }
        .textStyle(.label)
        .foregroundStyle(Palette.onGlass)
        .padding(.vertical, LabelPadding.vertical)
        .padding(.horizontal, LabelPadding.horizontal)
        .overlay { Capsule().strokeBorder(Palette.glassLine, lineWidth: MarkSize.hairline) }
        .fixedSize()
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(words)
    }
}

#if DEBUG
#Preview {
    OnGlass { LiveLabel(words: SessionWording.running) }
}
#endif
