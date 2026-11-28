// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct ChecklistRow: View {
    enum State {
        case said(String)
        case action(String, perform: () -> Void)
    }

    let mark: ChecklistMarkKind
    let subject: String
    let reason: String
    var everyReasonItMayShow: [String] = []
    let state: State
    var details: [String] = []

    var body: some View {
        HStack(alignment: .firstTextBaseline, spacing: Spacing.betweenRows) {
            ChecklistMark(kind: mark)
                .frame(width: Width.markColumn, alignment: .leading)
                .alignmentGuide(.firstTextBaseline) { $0[VerticalAlignment.center] + Spacing.unit }
            VStack(alignment: .leading, spacing: 1) {
                Text(verbatim: subject).textStyle(.body)
                ZStack(alignment: .topLeading) {
                    ForEach(everyReasonItMayShow, id: \.self) { Text(verbatim: $0).hidden() }
                    Text(verbatim: reason)
                }
                .textStyle(.reason)
                .fixedSize(horizontal: false, vertical: true)
                if !details.isEmpty {
                    DetailsDisclosure(details: details)
                        .padding(.top, Spacing.unit)
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            stateView
        }
        .padding(.vertical, Spacing.betweenRows)
        .accessibilityElement(children: .combine)
    }

    @ViewBuilder private var stateView: some View {
        switch state {
        case .said(let words):
            Text(verbatim: words).textStyle(.small)
        case .action(let title, let perform):
            Button(title, action: perform)
                .buttonStyle(.plain)
                .foregroundStyle(Palette.ember)
                .textStyle(.small)
        }
    }
}

#if DEBUG
#Preview {
    OnGlass {
        VStack(spacing: 0) {
            ChecklistRow(mark: .done, subject: "Accessibility",
                         reason: "So Sapiens can tell which app has keyboard focus. It does not read what is in the app.",
                         state: .said("Granted"))
            Hairline()
            ChecklistRow(mark: .notCovered, subject: "A second display", reason: "Connected. What it shows cannot be known.",
                         state: .said("Will be noted"))
        }
        .frame(width: Width.invitationFlow - 2 * Spacing.windowSides)
    }
}
#endif
