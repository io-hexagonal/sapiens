// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum SiteLink {
    case howItWorks
    case reportPage

    var pathOnTheSite: String {
        switch self {
        case .howItWorks: "details/"
        case .reportPage: "report/"
        }
    }

    func address(on siteAddress: URL) -> URL {
        siteAddress.appendingPathComponent(pathOnTheSite, isDirectory: true)
    }
}
