// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

extension Timer {
    static func repeating(every interval: TimeInterval, _ block: @escaping () -> Void) -> Timer {
        let modeThatKeepsFiringWhileMenusAreOpen = RunLoop.Mode.common
        let timer = Timer(timeInterval: interval, repeats: true) { _ in block() }
        RunLoop.main.add(timer, forMode: modeThatKeepsFiringWhileMenusAreOpen)
        return timer
    }
}
