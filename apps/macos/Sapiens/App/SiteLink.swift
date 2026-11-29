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

    func address(on siteAddress: URL, carrying bytes: Data) -> URL? {
        var parts = URLComponents(url: address(on: siteAddress), resolvingAgainstBaseURL: true)
        parts?.fragment = bytes.base64url
        return parts?.url
    }
}
