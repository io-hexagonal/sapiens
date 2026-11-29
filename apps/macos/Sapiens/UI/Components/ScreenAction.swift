// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct ScreenAction {
    enum Shortcut {
        case usualForItsPlace, none, cancel
    }

    let title: String
    let shortcut: Shortcut
    let perform: () -> Void

    init(_ title: String, shortcut: Shortcut = .usualForItsPlace, perform: @escaping () -> Void) {
        self.title = title
        self.shortcut = shortcut
        self.perform = perform
    }

    func keyboardShortcut(usual: KeyboardShortcut?) -> KeyboardShortcut? {
        switch shortcut {
        case .usualForItsPlace: usual
        case .none: nil
        case .cancel: .cancelAction
        }
    }
}
