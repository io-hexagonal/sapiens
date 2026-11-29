// SPDX-License-Identifier: AGPL-3.0-only
#if DEBUG
import Foundation

struct ReportPageLink {
    let address: URL

    init?(siteAddress: URL, reportAsTheCoreWroteIt: Data) {
        guard let address = SiteLink.reportPage.address(on: siteAddress, carrying: reportAsTheCoreWroteIt) else { return nil }
        self.address = address
    }
}
#endif
