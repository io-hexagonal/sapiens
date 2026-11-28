// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct EndSessionConfirmation: View {
    @Environment(SessionEngine.self) private var engine
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        ScreenFrame(width: Width.standingAlone, depth: .glass,
                    actions: ActionBar(quiet: ScreenAction("End session", shortcut: .none) {
                                           dismiss()
                                           engine.endSession()
                                       },
                                       primary: ScreenAction("Keep the session") { dismiss() })) {
            Text("End the session now?")
                .textStyle(.title)
                .accessibilityAddTraits(.isHeader)
        }
    }
}

#if DEBUG
#Preview {
    EndSessionConfirmation()
        .withThePreviewsObjects()
}
#endif
