// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum AppLocation {
    private static let applicationsFolders = ["/Applications/", "\(NSHomeDirectory())/Applications/"]
    private static let folderOfATranslocatedApp = "/AppTranslocation/"

    static var isInTheApplicationsFolder: Bool {
        let path = Bundle.main.bundlePath
        return applicationsFolders.contains { path.hasPrefix($0) }
    }

    static var isInAReadOnlyPlace: Bool {
        let isOnAReadOnlyVolume = (try? Bundle.main.bundleURL.resourceValues(forKeys: [.volumeIsReadOnlyKey]))?.volumeIsReadOnly ?? false
        return Bundle.main.bundlePath.contains(folderOfATranslocatedApp) || isOnAReadOnlyVolume
    }
}
