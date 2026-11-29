// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct NumberedSteps: View {
    struct Step {
        let title: String
        let detail: String
    }

    let heading: String
    let steps: [Step]

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            Text(verbatim: heading)
                .textStyle(.heading)
                .padding(.bottom, Spacing.underAColumnHeading)
                .accessibilityAddTraits(.isHeader)
            ForEach(Array(steps.enumerated()), id: \.offset) { position, step in
                if position > 0 { Hairline() }
                HStack(alignment: .firstTextBaseline, spacing: 0) {
                    Text(verbatim: "\(position + 1)")
                        .foregroundStyle(Palette.ember)
                        .textStyle(.title)
                        .frame(width: Width.markColumn, alignment: .leading)
                        .accessibilityHidden(true)
                    VStack(alignment: .leading, spacing: Spacing.unit / 2) {
                        Text(verbatim: step.title).textStyle(.bodyEmphasis)
                        Text(verbatim: step.detail).textStyle(.reason)
                    }
                    .fixedSize(horizontal: false, vertical: true)
                }
                .padding(.vertical, Spacing.betweenRows)
                .accessibilityElement(children: .combine)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

#if DEBUG
#Preview {
    OnGlass {
        NumberedSteps(heading: WhatHappensNext.heading,
                      steps: WhatHappensNext(invitation: PreviewFixtures.invitation(level: .full), now: .now).steps
                          .map { .init(title: $0.title, detail: $0.detail) })
            .frame(width: Width.invitationFlow - 2 * Spacing.windowSides)
    }
}
#endif
