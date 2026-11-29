// SPDX-License-Identifier: AGPL-3.0-only
#if DEBUG
import Foundation

struct ReportPageLink {
    private static let pathOfTheReportPage = "report/"

    let address: URL

    init(siteAddress: URL, reportFile: URL) throws {
        let reportAsItWasSaved = try Data(contentsOf: reportFile)
        let page = siteAddress.appendingPathComponent(Self.pathOfTheReportPage, isDirectory: true)
        var parts = URLComponents(url: page, resolvingAgainstBaseURL: true)
        parts?.fragment = Self.base64url(reportAsItWasSaved)
        guard let address = parts?.url else { throw URLError(.badURL) }
        self.address = address
    }

    static func base64url(_ bytes: Data) -> String {
        bytes.base64EncodedString()
            .replacingOccurrences(of: "+", with: "-")
            .replacingOccurrences(of: "/", with: "_")
            .replacingOccurrences(of: "=", with: "")
    }
}
#endif
