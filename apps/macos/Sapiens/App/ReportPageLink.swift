// SPDX-License-Identifier: AGPL-3.0-only
#if DEBUG
import Foundation

struct ReportPageLink {
    let address: URL

    init?(siteAddress: URL, reportAsTheCoreWroteIt: Data) {
        var parts = URLComponents(url: SiteLink.reportPage.address(on: siteAddress), resolvingAgainstBaseURL: true)
        parts?.fragment = reportAsTheCoreWroteIt.base64url
        guard let address = parts?.url else { return nil }
        self.address = address
    }
}
#endif
