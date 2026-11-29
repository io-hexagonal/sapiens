// SPDX-License-Identifier: AGPL-3.0-only
import CoreGraphics

struct WindowSharingState {
    let reported: Int?
    let canBeRead: Bool

    var isHiddenFromCapture: Bool {
        canBeRead && reported == Int(CGWindowSharingType.none.rawValue)
    }
}
