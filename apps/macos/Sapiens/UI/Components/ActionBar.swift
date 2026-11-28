// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct ActionBar: View {
    var text: ScreenAction?
    var quiet: ScreenAction?
    var primary: ScreenAction?

    var body: some View {
        HStack(spacing: Spacing.betweenActions) {
            if let text {
                button(for: text)
                    .buttonStyle(.plain)
                    .foregroundStyle(Palette.onGlassSecondary)
                    .keyboardShortcut(text.keyboardShortcut(usual: nil))
            }
            Spacer(minLength: 0)
            if let quiet {
                button(for: quiet)
                    .buttonStyle(.bordered)
                    .keyboardShortcut(quiet.keyboardShortcut(usual: nil))
            }
            if let primary {
                button(for: primary)
                    .buttonStyle(.borderedProminent)
                    .tint(Palette.marble)
                    .foregroundStyle(Palette.onMarble)
                    .keyboardShortcut(primary.keyboardShortcut(usual: .defaultAction))
            }
        }
        .controlSize(.large)
        .textStyle(.body)
    }

    @ViewBuilder private func button(for action: ScreenAction) -> some View {
        switch action.effect {
        case .perform(let perform):
            Button(action.title, action: perform)
        case .share(let file):
            ShareLink(item: file) { Text(action.title) }
        }
    }
}

#if DEBUG
#Preview {
    OnGlass {
        ActionBar(text: ScreenAction("I would rather not use this") {}, quiet: ScreenAction("Read how it works") {},
                  primary: ScreenAction("Agree and get ready") {})
            .frame(width: Width.invitationFlow - 2 * Spacing.windowSides)
    }
}
#endif
