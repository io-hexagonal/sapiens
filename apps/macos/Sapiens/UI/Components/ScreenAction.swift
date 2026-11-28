// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct ScreenAction {
    enum Shortcut {
        case usualForItsPlace, none, cancel
    }

    enum Effect {
        case perform(() -> Void)
        case share(URL)
    }

    let title: String
    let shortcut: Shortcut
    let effect: Effect

    init(_ title: String, shortcut: Shortcut = .usualForItsPlace, perform: @escaping () -> Void) {
        self.title = title
        self.shortcut = shortcut
        effect = .perform(perform)
    }

    init(_ title: String, sharing file: URL) {
        self.title = title
        shortcut = .none
        effect = .share(file)
    }

    func keyboardShortcut(usual: KeyboardShortcut?) -> KeyboardShortcut? {
        switch shortcut {
        case .usualForItsPlace: usual
        case .none: nil
        case .cancel: .cancelAction
        }
    }
}
