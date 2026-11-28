// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct Hairline: View {
    var body: some View {
        Rectangle()
            .fill(Palette.glassLine)
            .frame(height: MarkSize.hairline)
            .accessibilityHidden(true)
    }
}

#if DEBUG
#Preview {
    OnGlass { Hairline().frame(width: Width.standingAlone) }
}
#endif
