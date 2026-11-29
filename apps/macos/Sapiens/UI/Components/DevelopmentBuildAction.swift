// SPDX-License-Identifier: AGPL-3.0-only
#if DEBUG
import SwiftUI

struct DevelopmentBuildAction: View {
    let title: String
    let perform: () -> Void

    var body: some View {
        HStack(spacing: Spacing.betweenActions) {
            Text("Development build")
                .textStyle(.label)
                .foregroundStyle(Palette.onGlassTertiary)
                .padding(.vertical, LabelPadding.vertical)
                .padding(.horizontal, LabelPadding.horizontal)
                .overlay {
                    Capsule().strokeBorder(Palette.onGlassTertiary, style: StrokeStyle(lineWidth: MarkSize.hairline, dash: MarkSize.dash))
                }
                .fixedSize()
            Button(title, action: perform)
                .buttonStyle(.plain)
                .foregroundStyle(Palette.onGlassSecondary)
                .textStyle(.small)
        }
    }
}

#Preview {
    OnGlass { DevelopmentBuildAction(title: "Read it as the interviewer") {} }
}
#endif
