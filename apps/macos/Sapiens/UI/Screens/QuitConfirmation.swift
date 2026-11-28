// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct QuitConfirmation: View {
    let endSessionAndQuit: () -> Void
    let keepTheSession: () -> Void

    var body: some View {
        ScreenFrame(width: Width.standingAlone, depth: .glass,
                    actions: ActionBar(quiet: ScreenAction("End session and quit", shortcut: .none, perform: endSessionAndQuit),
                                       primary: ScreenAction("Keep the session", perform: keepTheSession))) {
            Text("Quitting ends the session")
                .textStyle(.title)
                .accessibilityAddTraits(.isHeader)
        }
    }
}

#if DEBUG
#Preview {
    QuitConfirmation(endSessionAndQuit: {}, keepTheSession: {})
        .withThePreviewsObjects()
}
#endif
