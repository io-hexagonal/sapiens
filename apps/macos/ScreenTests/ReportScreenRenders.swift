// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI
import XCTest

@MainActor
final class ReportScreenRenders: XCTestCase {
    private func render(_ screen: Screen, named name: String) throws {
        try ScreenRendering.render(SessionWindow(screen: screen, readiness: PreviewFixtures.readiness, live: PreviewFixtures.live),
                                   named: name)
    }

    func testTheReportOfASession() throws {
        let concluded = try XCTUnwrap(PreviewFixtures.concluded(under: PreviewFixtures.invitation(), isRehearsal: false))
        try render(.report(concluded, reportFile: PreviewFixtures.reportFile, failure: nil, hasALinkSetAside: false), named: "report")
        try render(.report(concluded, reportFile: nil, failure: PreviewFixtures.reportNotSaved, hasALinkSetAside: true),
                   named: "report-not-saved")
    }

    func testTheReportOfARehearsal() throws {
        let underTheInvitation = try XCTUnwrap(PreviewFixtures.concluded(under: PreviewFixtures.invitation(), isRehearsal: true))
        try render(.rehearsalReport(underTheInvitation, reportFile: PreviewFixtures.reportFile, failure: nil), named: "rehearsal-report")
        let alone = try XCTUnwrap(PreviewFixtures.concluded(under: nil, isRehearsal: true))
        try render(.rehearsalReport(alone, reportFile: PreviewFixtures.reportFile, failure: nil), named: "rehearsal-report-with-no-invitation")
        try render(.rehearsalReport(underTheInvitation, reportFile: nil, failure: PreviewFixtures.reportNotSaved), named: "rehearsal-report-not-saved")
    }

    func testRemoval() throws {
        try ScreenRendering.render(RemovalScreen(), named: "removal")
    }
}
