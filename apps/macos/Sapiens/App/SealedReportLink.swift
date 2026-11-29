// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct SealedReportLink: Equatable {
    static let mostCharactersMailCarriesWhole = 2000

    let address: URL

    init?(siteAddress: URL, sealedReport: Data) {
        guard let address = SiteLink.reportPage.address(on: siteAddress, carrying: sealedReport),
              address.absoluteString.count <= Self.mostCharactersMailCarriesWhole else { return nil }
        self.address = address
    }
}
