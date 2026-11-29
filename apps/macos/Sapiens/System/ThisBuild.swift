// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum ThisBuild {
    private static let whenTheBundleDoesNotSay = "unknown"

    static var writerOfReports: ReportWriter {
        ReportWriter(version: stated(under: "CFBundleShortVersionString"), build: stated(under: "CFBundleVersion"))
    }

    private static func stated(under key: String) -> String {
        Bundle.main.object(forInfoDictionaryKey: key) as? String ?? whenTheBundleDoesNotSay
    }
}
