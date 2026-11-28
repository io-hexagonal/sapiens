// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct DetailsDisclosure: View {
    private static let turnOfAnOpenChevron = Angle.degrees(90)

    let details: [String]

    @State private var isOpen = false

    var body: some View {
        VStack(alignment: .leading, spacing: Spacing.unit * 2) {
            Button {
                isOpen.toggle()
            } label: {
                HStack(spacing: Spacing.unit) {
                    Image(systemName: "chevron.right")
                        .imageScale(.small)
                        .rotationEffect(isOpen ? Self.turnOfAnOpenChevron : .zero)
                    Text("Details")
                }
                .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .foregroundStyle(Palette.onGlassTertiary)
            .textStyle(.small)
            .accessibilityValue(isOpen ? "Shown" : "Hidden")
            if isOpen {
                Text(verbatim: details.joined(separator: "\n"))
                    .textStyle(.small)
                    .textSelection(.enabled)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .fixedSize(horizontal: false, vertical: true)
            }
        }
    }
}

#if DEBUG
#Preview {
    OnGlass { DetailsDisclosure(details: PreviewFixtures.refusals[3].problems).frame(width: Width.standingAlone) }
}
#endif
