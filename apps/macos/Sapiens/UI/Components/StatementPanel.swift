// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct StatementPanel: View {
    var leadIn: String?
    let statement: EmphasisedSentence

    init(leadIn: String? = nil, statement: EmphasisedSentence) {
        self.leadIn = leadIn
        self.statement = statement
    }

    init(leadIn: String? = nil, statement: String) {
        self.init(leadIn: leadIn, statement: EmphasisedSentence(statement))
    }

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
        let sentence = Text("\(Text(verbatim: statement.before))\(Text(verbatim: statement.emphasised).fontWeight(.semibold).foregroundStyle(Palette.onGlass))\(Text(verbatim: statement.after))")
        guard let leadIn else { return sentence }
        return Text("\(Text(verbatim: leadIn).fontWeight(.semibold).foregroundStyle(Palette.onGlass)) \(sentence)")
    }
}

#if DEBUG
#Preview {
    OnGlass {
        let wording = InvitationWording(invitation: PreviewFixtures.invitation())
        StatementPanel(leadIn: wording.policyLeadIn, statement: wording.policySentence.followed(by: wording.howTheReportTravels))
            .frame(width: Width.invitationFlow - 2 * Spacing.windowSides)
    }
}
#endif
