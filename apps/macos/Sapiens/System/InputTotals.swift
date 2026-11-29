// SPDX-License-Identifier: AGPL-3.0-only
import CoreGraphics

struct InputTotals {
    var keys: UInt32
    var clicks: UInt32
    var scrolls: UInt32

    static func read() -> InputTotals {
        func count(_ type: CGEventType) -> UInt32 {
            CGEventSource.counterForEventType(.combinedSessionState, eventType: type)
        }
        return InputTotals(keys: count(.keyDown),
                             clicks: count(.leftMouseDown) &+ count(.rightMouseDown) &+ count(.otherMouseDown),
                             scrolls: count(.scrollWheel))
    }

    func since(_ earlier: InputTotals) -> InputCounts {
        func grown(_ now: UInt32, from before: UInt32) -> UInt32 {
            let wasRestartedBySystem = now < before
            return wasRestartedBySystem ? 0 : now - before
        }
        return InputCounts(keys: grown(keys, from: earlier.keys), clicks: grown(clicks, from: earlier.clicks),
                           scrolls: grown(scrolls, from: earlier.scrolls))
    }
}
