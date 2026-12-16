// SPDX-License-Identifier: AGPL-3.0-only
import Foundation
import NetworkExtension

final class ContentFilterSwitch {
    private static let secondsBetweenReadings: TimeInterval = 5

    private(set) var isOn = false

    private var isReading = false
    private var observer: NSObjectProtocol?
    private var timer: Timer?

    deinit {
        stopReading()
    }

    func startReading() {
        stopReading()
        isReading = true
        observer = NotificationCenter.default.addObserver(forName: .NEFilterConfigurationDidChange, object: nil, queue: .main) { [weak self] _ in
            self?.read()
        }
        timer = Timer.repeating(every: Self.secondsBetweenReadings) { [weak self] in self?.read() }
        read()
    }

    func stopReading() {
        isReading = false
        isOn = false
        timer?.invalidate()
        timer = nil
        if let observer { NotificationCenter.default.removeObserver(observer) }
        observer = nil
    }

    private func read() {
        let manager = NEFilterManager.shared()
        manager.loadFromPreferences { [weak self] refusal in
            DispatchQueue.main.async {
                guard let self, self.isReading else { return }
                self.isOn = refusal == nil && manager.isEnabled
            }
        }
    }
}
