// SPDX-License-Identifier: AGPL-3.0-only
import CoreGraphics

enum WindowList {
    struct Window {
        let id: CGWindowID
        let pid: pid_t
        let ownerName: String
        let title: String?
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

    static func onScreen() -> [Window] {
        list([.optionOnScreenOnly, .excludeDesktopElements])
    }

    static func hiddenFromCaptureOffScreen() -> [Window] {
        let visible = Set(onScreen().map(\.id))
        return list([.optionAll]).filter { $0.isHiddenFromCapture && !visible.contains($0.id) && !$0.isMenuBarOrDock }
    }

    private static func list(_ options: CGWindowListOption) -> [Window] {
        guard let raw = CGWindowListCopyWindowInfo(options, kCGNullWindowID) as? [[String: Any]] else { return [] }
        return raw.compactMap { info in
            guard let id = info[kCGWindowNumber as String] as? CGWindowID,
                  let pid = info[kCGWindowOwnerPID as String] as? pid_t,
                  let boundsInfo = info[kCGWindowBounds as String] as? [String: Any],
                  let bounds = CGRect(dictionaryRepresentation: boundsInfo as CFDictionary) else { return nil }
            let sharingState = info[kCGWindowSharingState as String] as? Int
            return Window(id: id, pid: pid,
                          ownerName: info[kCGWindowOwnerName as String] as? String ?? "",
                          title: info[kCGWindowName as String] as? String,
                          layer: info[kCGWindowLayer as String] as? Int ?? 0,
                          bounds: bounds,
                          alpha: info[kCGWindowAlpha as String] as? Double ?? 1,
                          isHiddenFromCapture: sharingState == Int(CGWindowSharingType.none.rawValue))
        }
    }
}
