// SPDX-License-Identifier: AGPL-3.0-only
import CoreGraphics

/// Running totals of input events for the whole system. Counts only; needs no permission.
struct InputCounters {
    var keys: UInt32
    var clicks: UInt32
    var scrolls: UInt32

    static func read() -> InputCounters {
        func count(_ type: CGEventType) -> UInt32 {
            CGEventSource.counterForEventType(.combinedSessionState, eventType: type)
        }
        return InputCounters(keys: count(.keyDown),
                             clicks: count(.leftMouseDown) &+ count(.rightMouseDown) &+ count(.otherMouseDown),
                             scrolls: count(.scrollWheel))
    }

    /// How many events happened since an earlier reading. A total that went backwards was
    /// restarted by the system, which counts as nothing new, not as billions of events.
    func since(_ earlier: InputCounters) -> InputCounts {
        func grown(_ now: UInt32, from before: UInt32) -> UInt32 { now >= before ? now - before : 0 }
        return InputCounts(keys: grown(keys, from: earlier.keys), clicks: grown(clicks, from: earlier.clicks),
                           scrolls: grown(scrolls, from: earlier.scrolls))
    }
}
