// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct EvidenceLedger: View {
    let lines: [EvidenceLine]
    var notProofLine: String?

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            Hairline()
            ForEach(lines, id: \.self) { line in
                HStack(alignment: .firstTextBaseline, spacing: Spacing.betweenSeenAndMeasure) {
                    Text(verbatim: line.seen)
                        .textStyle(.evidence)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .fixedSize(horizontal: false, vertical: true)
                    measure(of: line)
                }
                .padding(.vertical, Spacing.aroundARow)
                .accessibilityElement(children: .combine)
                Hairline()
            }
            if let notProofLine {
                Text(verbatim: notProofLine)
                    .textStyle(.reason)
                    .fixedSize(horizontal: false, vertical: true)
                    .padding(.top, Spacing.betweenRows)
            }
        }
        .padding(.top, Spacing.aboveALedger)
    }

    @ViewBuilder private func measure(of line: EvidenceLine) -> some View {
        if !line.services.isEmpty {
            HStack(alignment: .firstTextBaseline, spacing: Spacing.besideAServiceMark) {
                ServiceMarkRow(services: line.services, side: ImageSize.serviceMark)
                    .alignmentGuide(.firstTextBaseline) { $0[VerticalAlignment.center] + Spacing.unit }
                    .accessibilityHidden(true)
                Text(verbatim: line.services.joined(separator: ", "))
                    .textStyle(.measure)
                    .fixedSize()
            }
        } else if let measure = line.measure {
            Text(verbatim: measure)
                .textStyle(.measure)
                .multilineTextAlignment(.trailing)
                .fixedSize()
        }
    }
}

#if DEBUG
#Preview {
    OnGlass(depth: .deep) {
        EvidenceLedger(lines: [
            EvidenceLine(seen: "Contacted listed AI services", measure: nil, services: ["OpenAI", "Deepgram"]),
            EvidenceLine(seen: "Had windows that screen capture cannot see", measure: "28m 10s", services: []),
        ], notProofLine: "It is evidence, not proof: it shows what this program did, not what the candidate did with it.")
        .frame(width: Width.invitationFlow - 2 * Spacing.windowSides)
    }
}
#endif
