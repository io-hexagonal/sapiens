// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct AskerLine: View {
    let logo: Data?
    let words: String

    var body: some View {
        HStack(spacing: Spacing.besideALogo) {
            CompanyLogo(imageData: logo, side: ImageSize.companyLogo)
            Text(verbatim: words).textStyle(.small)
        }
        .accessibilityElement(children: .combine)
    }
}

#if DEBUG
#Preview {
    OnGlass {
        AskerLine(logo: PreviewFixtures.invitation().logoImageData,
                  words: InvitationWording(invitation: PreviewFixtures.invitation()).askerLine)
    }
}
#endif
