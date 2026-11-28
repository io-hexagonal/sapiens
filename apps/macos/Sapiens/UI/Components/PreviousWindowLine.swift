// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct PreviousWindowLine: View {
    let whatIsDoneThere: String

    @Environment(\.openWindow) private var openWindow

    var body: some View {
        HStack(spacing: Spacing.betweenActions) {
            Text(verbatim: whatIsDoneThere).textStyle(.reason)
            Button("Open the previous window") { openWindow(id: WindowRequests.idOfThePreviousWindow) }
                .buttonStyle(.plain)
                .foregroundStyle(Palette.onGlass)
                .textStyle(.reason)
        }
        .padding(.top, Spacing.betweenRows)
    }
}
