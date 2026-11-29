// SPDX-License-Identifier: AGPL-3.0-only
import CoreGraphics

enum WindowList {
    struct Window {
        let id: CGWindowID
        let pid: pid_t
        let ownerName: String
        let layer: Int
        let bounds: CGRect
        let alpha: Double
        let isHiddenFromCapture: Bool

        var isNormalLevel: Bool {
            layer == Int(CGWindowLevelForKey(.normalWindow))
        }

        var isMenuBarOrDock: Bool {
            layer == Int(CGWindowLevelForKey(.mainMenuWindow)) || ownerName == "Window Server" || ownerName == "Dock"
        }
    }

    static func onScreenFrontToBack() -> [Window] {
        list([.optionOnScreenOnly, .excludeDesktopElements])
    }

    static func onScreenWithoutTheMenuBarAndDock() -> [Window] {
        onScreenFrontToBack().filter { !$0.isMenuBarOrDock }
    }

    static func offScreenHiddenFromCapture() -> [Window] {
        let visible = Set(onScreenFrontToBack().map(\.id))
        return list([.optionAll]).filter { $0.isHiddenFromCapture && !visible.contains($0.id) && !$0.isMenuBarOrDock }
    }

    private static func list(_ options: CGWindowListOption) -> [Window] {
        let canReadSharingState = CGPreflightScreenCaptureAccess()
        guard let raw = CGWindowListCopyWindowInfo(options, kCGNullWindowID) as? [[String: Any]] else { return [] }
        return raw.compactMap { info in
            guard let id = info[kCGWindowNumber as String] as? CGWindowID,
                  let pid = info[kCGWindowOwnerPID as String] as? pid_t,
                  let boundsInfo = info[kCGWindowBounds as String] as? [String: Any],
                  let bounds = CGRect(dictionaryRepresentation: boundsInfo as CFDictionary) else { return nil }
            let sharing = WindowSharingState(reported: info[kCGWindowSharingState as String] as? Int, canBeRead: canReadSharingState)
            return Window(id: id, pid: pid,
                          ownerName: info[kCGWindowOwnerName as String] as? String ?? "",
                          layer: info[kCGWindowLayer as String] as? Int ?? 0,
                          bounds: bounds,
                          alpha: info[kCGWindowAlpha as String] as? Double ?? 1,
                          isHiddenFromCapture: sharing.isHiddenFromCapture)
        }
    }
}
