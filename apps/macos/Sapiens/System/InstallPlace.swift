// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum InstallPlace {
    private static let foldersWhereAppsAreNormallyInstalled = ["/Applications/", "/System/", "/Library/", "/usr/", "/opt/", "/bin/", "/sbin/"]
    private static let applicationsFolderAnywhere = "/Applications/"

    static func isUnusual(root: String) -> Bool {
        !foldersWhereAppsAreNormallyInstalled.contains { root.hasPrefix($0) } && !isInAnApplicationsFolderOfAUser(root)
    }

    private static func isInAnApplicationsFolderOfAUser(_ root: String) -> Bool {
        root.contains(applicationsFolderAnywhere)
    }
}
