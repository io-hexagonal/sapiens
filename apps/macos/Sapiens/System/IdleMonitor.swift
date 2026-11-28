// SPDX-License-Identifier: AGPL-3.0-only
import CoreGraphics
import Foundation

/// Seconds since the user last touched the mouse or keyboard. Needs no permission.
enum IdleMonitor {
    static var secondsSinceLastInput: TimeInterval {
        // ~0 is kCGAnyInputEventType.
        CGEventSource.secondsSinceLastEventType(.combinedSessionState, eventType: CGEventType(rawValue: ~0)!)
    }
}
