// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum ThisBuild {
    private static let whenTheBundleDoesNotSay = "unknown"

    static var writerOfReports: ReportWriter {
        writerOfReports(statedIn: .main)
    }

    static func writerOfReports(statedIn bundle: Bundle) -> ReportWriter {
        ReportWriter(version: stated(under: "CFBundleShortVersionString", in: bundle), build: stated(under: "CFBundleVersion", in: bundle))
    }

    private static func stated(under key: String, in bundle: Bundle) -> String {
        bundle.object(forInfoDictionaryKey: key) as? String ?? whenTheBundleDoesNotSay
    }
}
