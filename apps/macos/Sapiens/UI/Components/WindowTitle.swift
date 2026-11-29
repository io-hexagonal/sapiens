// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct WindowTitle: View {
    let title: String

    var body: some View {
        HStack(spacing: Spacing.besideAServiceMark) {
            AssetCatalog.image("Mark")
                .renderingMode(.template)
                .resizable()
                .aspectRatio(contentMode: .fit)
                .frame(width: MarkSize.windowTitle, height: MarkSize.windowTitle)
                .foregroundStyle(Palette.ember)
                .accessibilityHidden(true)
            Text(verbatim: title)
                .textStyle(.heading)
        }
    }
}

#if DEBUG
#Preview {
    OnGlass { WindowTitle(title: "Sapiens") }
}
#endif
