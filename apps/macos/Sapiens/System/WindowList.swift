// SPDX-License-Identifier: AGPL-3.0-only
import CoreGraphics

/// The windows currently on screen, front to back. Owner and position need no permission.
enum WindowList {
    struct Window {
        let id: CGWindowID
        let pid: pid_t
        let ownerName: String
        let title: String?
        let layer: Int
        let bounds: CGRect
        let alpha: Double
        /// True when the window excludes itself from screenshots and screen sharing.
        let isHiddenFromCapture: Bool

        /// The menu bar and Dock: clicking them is not "using" the process that draws them.
        var isSystemChrome: Bool {
            layer == Int(CGWindowLevelForKey(.mainMenuWindow)) || ownerName == "Window Server" || ownerName == "Dock"
        }
    }

    static func onScreen() -> [Window] {
        list([.optionOnScreenOnly, .excludeDesktopElements])
    }

    /// Windows that exclude themselves from capture and are not on screen right now
    /// (minimised, on another desktop, or ordered out): kept ready rather than shown.
    static func hiddenFromCaptureOffScreen() -> [Window] {
        let visible = Set(onScreen().map(\.id))
        return list([.optionAll]).filter { $0.isHiddenFromCapture && !visible.contains($0.id) && !$0.isSystemChrome }
    }

    private static func list(_ options: CGWindowListOption) -> [Window] {
        guard let raw = CGWindowListCopyWindowInfo(options, kCGNullWindowID) as? [[String: Any]] else { return [] }
        return raw.compactMap { info in
            guard let id = info[kCGWindowNumber as String] as? CGWindowID,
                  let pid = info[kCGWindowOwnerPID as String] as? pid_t,
                  let boundsInfo = info[kCGWindowBounds as String] as? [String: Any],
                  let bounds = CGRect(dictionaryRepresentation: boundsInfo as CFDictionary) else { return nil }
            return Window(id: id, pid: pid,
                          ownerName: info[kCGWindowOwnerName as String] as? String ?? "",
                          title: info[kCGWindowName as String] as? String,
                          layer: info[kCGWindowLayer as String] as? Int ?? 0,
                          bounds: bounds,
                          alpha: info[kCGWindowAlpha as String] as? Double ?? 1,
                          isHiddenFromCapture: (info[kCGWindowSharingState as String] as? Int) == 0)
        }
    }
}
