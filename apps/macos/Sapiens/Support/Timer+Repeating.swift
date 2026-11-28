// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

extension Timer {
    /// A repeating main-thread timer that keeps firing while menus are open.
    static func repeating(every interval: TimeInterval, _ block: @escaping () -> Void) -> Timer {
        let timer = Timer(timeInterval: interval, repeats: true) { _ in block() }
        RunLoop.main.add(timer, forMode: .common)
        return timer
    }
}
