// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct ScreenHeading: View {
    let display: String
    var sub: String?

    var body: some View {
        VStack(alignment: .leading, spacing: Spacing.underTheDisplay) {
            Text(verbatim: display)
                .textStyle(.display)
                .accessibilityAddTraits(.isHeader)
            if let sub {
                Text(verbatim: sub).textStyle(.sub)
            }
        }
        .fixedSize(horizontal: false, vertical: true)
        .padding(.bottom, Spacing.underTheSub)
    }
}

#if DEBUG
#Preview {
    OnGlass {
        ScreenHeading(display: "You have been invited to a session",
                      sub: InvitationWording(invitation: PreviewFixtures.invitation()).titleAndSchedule())
    }
}
#endif
