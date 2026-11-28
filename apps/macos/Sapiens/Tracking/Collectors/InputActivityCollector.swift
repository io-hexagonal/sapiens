// SPDX-License-Identifier: AGPL-3.0-only
import CoreGraphics
import Foundation

/// Counts mouse and keyboard events in short windows.
/// Reads the system's running event counters, so it sees how many events happened
/// but never which keys were pressed or where the pointer was. Needs no permission.
final class InputActivityCollector: Collector {
    private static let sampleInterval: TimeInterval = 10

    private struct Counters {
        var keys: UInt32, clicks: UInt32, moves: UInt32, scrolls: UInt32

        static func read() -> Counters {
            func count(_ type: CGEventType) -> UInt32 {
                CGEventSource.counterForEventType(.combinedSessionState, eventType: type)
            }
            return Counters(
                keys: count(.keyDown),
                clicks: count(.leftMouseDown) &+ count(.rightMouseDown) &+ count(.otherMouseDown),
                moves: count(.mouseMoved) &+ count(.leftMouseDragged),
                scrolls: count(.scrollWheel)
            )
        }
    }

    private let store: ActivityStore
    private var timer: Timer?
    private var previous = Counters.read()
    private var windowStart = Date()

    init(store: ActivityStore) {
        self.store = store
    }

    func start() {
        previous = Counters.read()
        windowStart = Date()
        timer = Timer.repeating(every: Self.sampleInterval) { [weak self] in self?.sample() }
    }

    func stop() {
        timer?.invalidate()
        timer = nil
        sample()
    }

    private func sample() {
        let now = Date()
        let current = Counters.read()
        let seconds = now.timeIntervalSince(windowStart)
        guard seconds >= 1 else { return }
        store.inputSamples.append(InputSample(
            start: windowStart,
            seconds: seconds,
            keyPresses: Int(current.keys &- previous.keys),
            mouseClicks: Int(current.clicks &- previous.clicks),
            mouseMoves: Int(current.moves &- previous.moves),
            scrolls: Int(current.scrolls &- previous.scrolls)
        ))
        previous = current
        windowStart = now
    }
}
