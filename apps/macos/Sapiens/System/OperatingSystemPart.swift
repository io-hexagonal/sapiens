// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum OperatingSystemPart {
    private static let foldersOfTheOperatingSystem = ["/System/", "/usr/", "/bin/", "/sbin/", "/Library/Apple/"]
    private static let foldersAnyoneCanInstallInto = ["/usr/local/"]
    private static let folderOfAppsPeopleOpen = "Applications"
    private static let folderOfUtilitiesPeopleOpen = "Utilities"

    static func isAmong(roots: Set<String>, isSignedByApple: (String) -> Bool) -> Bool {
        !roots.isEmpty && roots.allSatisfy { root in
            isInTheFoldersOfTheOperatingSystem(root) && !isAnAppPeopleOpen(root) && isSignedByApple(root)
        }
    }

    private static func isInTheFoldersOfTheOperatingSystem(_ root: String) -> Bool {
        foldersOfTheOperatingSystem.contains { root.hasPrefix($0) } && !foldersAnyoneCanInstallInto.contains { root.hasPrefix($0) }
    }

    private static func isAnAppPeopleOpen(_ root: String) -> Bool {
        guard AppIdentity.isRootOfAnAppBundle(root) else { return false }
        let folders = root.split(separator: "/").dropLast().map(String.init)
        let folderOfTheApp = folders.last
        let folderAboveIt = folders.dropLast().last
        return folderOfTheApp == folderOfAppsPeopleOpen
            || (folderOfTheApp == folderOfUtilitiesPeopleOpen && folderAboveIt == folderOfAppsPeopleOpen)
    }
}
