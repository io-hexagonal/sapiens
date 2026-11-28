// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct FailurePanel: View {
    let wording: FailureWording
    let reason: String
    let dismiss: () -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: Spacing.unit) {
            StatementPanel(leadIn: wording.leadIn, statement: wording.statement)
            HStack(alignment: .firstTextBaseline, spacing: Spacing.betweenActions) {
                DetailsDisclosure(details: [reason])
                Button("Dismiss", action: dismiss)
                    .buttonStyle(.plain)
                    .foregroundStyle(Palette.onGlassSecondary)
                    .textStyle(.small)
            }
        }
    }
}

#if DEBUG
#Preview {
    OnGlass {
        FailurePanel(wording: .sessionEndedWithoutReport(under: PreviewFixtures.invitation()),
                     reason: PreviewFixtures.rehearsalEndedWithoutReport.reason) {}
            .frame(width: Width.invitationFlow - 2 * Spacing.windowSides)
    }
}
#endif
