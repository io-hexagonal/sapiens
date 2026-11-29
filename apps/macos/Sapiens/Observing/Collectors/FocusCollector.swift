// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

final class FocusCollector: Collector {
    private static let secondsWithoutInputBeforeIdle: TimeInterval = 120
    private static let secondsBetweenReadings: TimeInterval = 1

    private(set) var focusedPID: pid_t?

    private let focus = FocusResolver()
    private var timer: Timer?

    func start() {
        focus.start()
        timer = Timer.repeating(every: Self.secondsBetweenReadings) { [weak self] in self?.readWhoHasFocus() }
        readWhoHasFocus()
    }

    func stop() {
        timer?.invalidate()
        timer = nil
        focus.stop()
        focusedPID = nil
    }

    private func readWhoHasFocus() {
        let isIdle = IdleMonitor.secondsSinceLastInput >= Self.secondsWithoutInputBeforeIdle
        focusedPID = isIdle ? nil : focus.resolve()
    }
}
