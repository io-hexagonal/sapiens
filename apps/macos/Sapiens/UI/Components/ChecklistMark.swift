// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct ChecklistMark: View {
    enum Kind {
        case done, toDo, notCovered
    }

    private static let shareOfTheMarkTheCheckFills = 0.5

    let kind: Kind

    var body: some View {
        mark
            .frame(width: MarkSize.checklist, height: MarkSize.checklist)
            .accessibilityHidden(true)
    }

    @ViewBuilder private var mark: some View {
        switch kind {
        case .done:
            Circle()
                .fill(Palette.onGlass)
                .overlay {
                    Image(systemName: "checkmark")
                        .resizable()
                        .aspectRatio(contentMode: .fit)
                        .fontWeight(.bold)
                        .foregroundStyle(Palette.onMarble)
                        .frame(width: MarkSize.checklist * Self.shareOfTheMarkTheCheckFills)
                }
        case .toDo:
            Circle().strokeBorder(Palette.onGlassTertiary, lineWidth: MarkSize.stroke)
        case .notCovered:
            Circle().strokeBorder(Palette.ember, style: StrokeStyle(lineWidth: MarkSize.stroke, dash: MarkSize.dash))
        }
    }
}

#if DEBUG
#Preview {
    OnGlass {
        HStack(spacing: Spacing.betweenRows) {
            ChecklistMark(kind: .done)
            ChecklistMark(kind: .toDo)
            ChecklistMark(kind: .notCovered)
        }
    }
}
#endif
