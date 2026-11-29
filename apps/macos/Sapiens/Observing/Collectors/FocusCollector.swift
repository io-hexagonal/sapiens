// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

final class FocusCollector: Collector {
    private static let secondsBetweenReadings: TimeInterval = 1

    private(set) var focusedPID: pid_t?
    private(set) var secondsSinceTheLastInput: UInt32 = 0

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
        secondsSinceTheLastInput = 0
    }

    private func readWhoHasFocus() {
        focusedPID = focus.resolve()
        secondsSinceTheLastInput = IdleMonitor.wholeSecondsSinceTheLastInput
    }
}
