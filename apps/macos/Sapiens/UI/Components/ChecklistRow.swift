// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct ChecklistRow: View {
    enum State {
        case said(String)
        case action(String, perform: () -> Void)

        var words: String {
            switch self {
            case .said(let words), .action(let words, _): words
            }
        }
    }

    struct QuietAction {
        let title: String
        let perform: () -> Void
    }

    let mark: ChecklistMarkKind
    let subject: String
    let reason: String
    var everyReasonItMayShow: [String] = []
    let state: State
    var details: [String] = []
    var steps: [GettingReadyChecklist.Step] = []
    var guidance: String?
    var everyGuidanceItMayShow: [String] = []
    var quietAction: QuietAction?

    var body: some View {
        VStack(alignment: .leading, spacing: Spacing.unit) {
            spoken(HStack(alignment: .firstTextBaseline, spacing: Spacing.betweenRows) {
                ChecklistMark(kind: mark)
                    .frame(width: Width.markColumn, alignment: .leading)
                    .alignmentGuide(.firstTextBaseline) { $0[VerticalAlignment.center] + Spacing.unit }
                VStack(alignment: .leading, spacing: 1) {
                    Text(verbatim: subject).textStyle(.body)
                    reserving(everyReasonItMayShow, for: reason)
                        .textStyle(.reason)
                }
                .frame(maxWidth: .infinity, alignment: .leading)
                stateView
            })
            if !steps.isEmpty || guidance != nil || quietAction != nil {
                VStack(alignment: .leading, spacing: Spacing.unit * 2) {
                    if !steps.isEmpty { stepList }
                    if guidance != nil || !everyGuidanceItMayShow.isEmpty {
                        reserving(everyGuidanceItMayShow, for: guidance ?? "")
                            .foregroundStyle(Palette.onGlass)
                            .textStyle(.reason)
                    }
                    if let quietAction {
                        Button(quietAction.title, action: quietAction.perform)
                            .buttonStyle(.plain)
                            .foregroundStyle(Palette.onGlassSecondary)
                            .textStyle(.small)
                    }
                }
                .padding(.top, Spacing.unit)
                .padding(.leading, Width.markColumn + Spacing.betweenRows)
            }
            if !details.isEmpty {
                DetailsDisclosure(details: details)
                    .padding(.leading, Width.markColumn + Spacing.betweenRows)
            }
        }
        .padding(.vertical, Spacing.betweenRows)
    }

    private func reserving(_ everyText: [String], for text: String) -> some View {
        ZStack(alignment: .topLeading) {
            ForEach(everyText, id: \.self) { Text(verbatim: $0).hidden() }
            Text(verbatim: text)
        }
        .fixedSize(horizontal: false, vertical: true)
    }

    private var stepList: some View {
        VStack(alignment: .leading, spacing: Spacing.unit) {
            ForEach(Array(steps.enumerated()), id: \.offset) { position, step in
                HStack(alignment: .firstTextBaseline, spacing: Spacing.betweenALabelsDotAndText) {
                    Image(systemName: symbol(of: step.progress))
                        .imageScale(.small)
                        .foregroundStyle(step.progress == .current ? AnyShapeStyle(Palette.ember) : AnyShapeStyle(Palette.onGlassTertiary))
                        .frame(width: MarkSize.checklist, alignment: .center)
                    Text(verbatim: step.words)
                        .foregroundStyle(step.progress == .current ? AnyShapeStyle(Palette.onGlass) : AnyShapeStyle(Palette.onGlassSecondary))
                }
                .textStyle(.small)
                .accessibilityElement(children: .ignore)
                .accessibilityLabel(Text(verbatim: "Step \(position + 1) of \(steps.count), \(spoken(step.progress)): \(step.words)"))
            }
        }
    }

    private func symbol(of progress: GettingReadyChecklist.Step.Progress) -> String {
        switch progress {
        case .done: "checkmark"
        case .current: "arrow.right"
        case .toCome: "circle"
        }
    }

    private func spoken(_ progress: GettingReadyChecklist.Step.Progress) -> String {
        switch progress {
        case .done: "done"
        case .current: "now"
        case .toCome: "to come"
        }
    }

    @ViewBuilder private func spoken(_ row: some View) -> some View {
        let spokenRow = row
            .accessibilityElement(children: .ignore)
            .accessibilityLabel(Text(verbatim: "\(subject), \(state.words)"))
            .accessibilityValue(Text(verbatim: [reason, guidance].compactMap { $0 }.joined(separator: " ")))
        switch state {
        case .said:
            spokenRow
        case .action(_, let perform):
            spokenRow.accessibilityAddTraits(.isButton).accessibilityAction(.default, perform)
        }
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
