// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct RemovalScreen: View {
    @Environment(Removal.self) private var removal
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        ScreenFrame(width: Width.standingAlone, depth: .glass,
                    actions: ActionBar(text: ScreenAction("Back", shortcut: .cancel) { dismiss() },
                                       primary: ScreenAction("Remove Sapiens", shortcut: .none, perform: removal.removeEverything))) {
            ScreenHeading(display: "Remove Sapiens from this Mac")
        }
    }
}

#if DEBUG
#Preview {
    RemovalScreen()
        .withThePreviewsObjects()
}
#endif
