// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct StartSessionConfirmation: View {
    let question: SessionStartQuestion

    @Environment(SessionEngine.self) private var engine
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        ScreenFrame(width: Width.standingAlone, depth: .glass,
                    actions: ActionBar(quiet: ScreenAction(question.start, shortcut: .none) {
                                           dismiss()
                                           engine.beginSession()
                                       },
                                       primary: ScreenAction(question.keep) { dismiss() })) {
            HStack(alignment: .firstTextBaseline, spacing: Spacing.besideAServiceMark) {
                Image(systemName: "exclamationmark.triangle.fill")
                    .foregroundStyle(Palette.ember)
                    .accessibilityHidden(true)
                Text(verbatim: question.title)
                    .textStyle(.title)
                    .foregroundStyle(Palette.ember)
                    .fixedSize(horizontal: false, vertical: true)
            }
            .accessibilityElement(children: .combine)
            .accessibilityAddTraits(.isHeader)
            .padding(.bottom, Spacing.betweenRows)
            Text(verbatim: question.body)
                .textStyle(.body)
                .fixedSize(horizontal: false, vertical: true)
        }
        .onExitCommand { dismiss() }
    }
}

#if DEBUG
#Preview {
    StartSessionConfirmation(question: SessionStartQuestion(title: "Start without the network observer?",
                                                            body: "The report will say that network connections were not covered.",
                                                            start: "Start without it"))
        .withThePreviewsObjects()
}
#endif
