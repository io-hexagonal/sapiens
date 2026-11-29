// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct ObservationColumns: View {
    struct Column {
        let heading: String
        let items: [String]
    }

    let observed: Column
    let neverRead: Column

    var body: some View {
        HStack(alignment: .top, spacing: Spacing.betweenColumns) {
            column(observed, itemColour: AnyShapeStyle(Palette.onGlass))
            column(neverRead, itemColour: AnyShapeStyle(Palette.onGlassSecondary))
        }
    }

    private func column(_ column: Column, itemColour: AnyShapeStyle) -> some View {
        VStack(alignment: .leading, spacing: 0) {
            Text(verbatim: column.heading)
                .textStyle(.heading)
                .padding(.bottom, Spacing.underAColumnHeading - Spacing.aroundAListItem)
                .accessibilityAddTraits(.isHeader)
            ForEach(column.items, id: \.self) { item in
                Text(verbatim: item)
                    .foregroundStyle(itemColour)
                    .textStyle(.listItem)
                    .padding(.vertical, Spacing.aroundAListItem)
                    .fixedSize(horizontal: false, vertical: true)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

#if DEBUG
#Preview {
    OnGlass {
        ObservationColumns(observed: .init(heading: "What Sapiens observes", items: InvitationWording.whatIsObserved(at: .full)),
                           neverRead: .init(heading: "What it never reads", items: InvitationWording.whatIsNeverRead))
            .frame(width: Width.invitationFlow - 2 * Spacing.windowSides)
    }
}
#endif
