// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct StatementPanel: View {
    var leadIn: String?
    let statement: String

    var body: some View {
        VStack(alignment: .leading, spacing: Spacing.aboveAPanelsText) {
            Hairline()
            words
                .foregroundStyle(Palette.onGlassSecondary)
                .textStyle(.body)
                .fixedSize(horizontal: false, vertical: true)
        }
    }

    private var words: Text {
        guard let leadIn else { return Text(verbatim: statement) }
        return Text("\(Text(verbatim: leadIn).fontWeight(.semibold).foregroundStyle(Palette.onGlass)) \(statement)")
    }
}

#if DEBUG
#Preview {
    OnGlass {
        let wording = InvitationWording(invitation: PreviewFixtures.invitation())
        StatementPanel(leadIn: wording.policyLeadIn, statement: "\(wording.policy) \(wording.howTheReportTravels)")
            .frame(width: Width.invitationFlow - 2 * Spacing.windowSides)
    }
}
#endif
