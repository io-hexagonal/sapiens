// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum SiteLink {
    case howItWorks

    var pathOnTheSite: String {
        switch self {
        case .howItWorks: "details/"
        }
    }
}
