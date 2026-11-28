// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct SessionPanel: View {
    let screen: Screen
    let live: LiveEvidence

    var body: some View {
        VStack(alignment: .leading, spacing: Spacing.betweenRows) {
            Text("Sapiens").textStyle(.body)
        }
        .padding(Spacing.insideAPanel)
        .frame(width: Width.menuBarPanel, alignment: .leading)
        .windowGlass(.glass)
    }
}

#if DEBUG
#Preview {
    SessionPanel(screen: .noInvitation(failure: nil), live: PreviewFixtures.live)
        .withThePreviewsObjects()
}
#endif
