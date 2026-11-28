// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct KeyValueGrid: View {
    struct Row: Identifiable {
        let key: String
        let value: String
        var isNew = false
        var id: String { "\(key)\n\(value)" }
    }

    let rows: [Row]

    var body: some View {
        Grid(alignment: .leading, horizontalSpacing: Spacing.betweenRows, verticalSpacing: Spacing.unit) {
            ForEach(rows) { row in
                GridRow {
                    Text(verbatim: row.key)
                        .textStyle(.reason)
                    Text(verbatim: row.value)
                        .foregroundStyle(row.isNew ? Palette.ember : Palette.onGlass)
                        .textStyle(.reason)
                        .gridColumnAlignment(.trailing)
                        .frame(maxWidth: .infinity, alignment: .trailing)
                }
                .accessibilityElement(children: .combine)
            }
        }
    }
}

#if DEBUG
#Preview {
    OnGlass {
        KeyValueGrid(rows: [
            .init(key: "For", value: InvitationWording(invitation: PreviewFixtures.invitation()).whoIsAsking),
            .init(key: "Not covered", value: "A second display", isNew: true),
        ])
        .frame(width: Width.menuBarPanel - 2 * Spacing.insideAPanel)
    }
}
#endif
