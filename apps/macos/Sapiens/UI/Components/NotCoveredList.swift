// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct NotCoveredList: View {
    let heading: String
    let blindSpots: [BlindSpot]
    var note: String?

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            Text(verbatim: heading)
                .textStyle(.heading)
                .accessibilityAddTraits(.isHeader)
            ForEach(Array(blindSpots.enumerated()), id: \.element) { position, blindSpot in
                if position > 0 { Hairline() }
                row(of: blindSpot)
            }
            if let note {
                Text(verbatim: note)
                    .textStyle(.small)
                    .fixedSize(horizontal: false, vertical: true)
                    .padding(.top, Spacing.unit)
            }
        }
    }

    private func row(of blindSpot: BlindSpot) -> some View {
        HStack(alignment: .firstTextBaseline, spacing: Spacing.betweenRows) {
            ChecklistMark(kind: .notCovered)
                .frame(width: Width.markColumn, alignment: .leading)
                .alignmentGuide(.firstTextBaseline) { $0[VerticalAlignment.center] + Spacing.unit }
            VStack(alignment: .leading, spacing: 1) {
                Text(verbatim: blindSpot.what).textStyle(.body)
                Text(verbatim: blindSpot.detail)
                    .textStyle(.reason)
                    .fixedSize(horizontal: false, vertical: true)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        }
        .padding(.vertical, Spacing.betweenRows)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(Text(verbatim: "\(blindSpot.what), not covered"))
        .accessibilityValue(Text(verbatim: blindSpot.detail))
    }
}

#if DEBUG
#Preview {
    OnGlass {
        NotCoveredList(heading: "Not covered right now", blindSpots: PreviewFixtures.coverageWhenASecondDisplayIsPluggedIn.notCovered)
            .frame(width: Width.invitationFlow - 2 * Spacing.windowSides)
    }
}
#endif
