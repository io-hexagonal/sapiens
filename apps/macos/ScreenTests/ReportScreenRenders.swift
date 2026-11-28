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
        let concluded = PreviewFixtures.reportOfASession
        try render(.report(concluded, reportFile: PreviewFixtures.reportFile, failure: nil, hasALinkSetAside: false), named: "report")
        try render(.report(PreviewFixtures.reportOfASessionWithNothingFound, reportFile: PreviewFixtures.reportFile, failure: nil,
                           hasALinkSetAside: false),
                   named: "report-with-nothing-found")
        try render(.report(concluded, reportFile: nil, failure: PreviewFixtures.reportNotSaved, hasALinkSetAside: true),
                   named: "report-not-saved")
        try ScreenRendering.render(ReportScreen(concluded: concluded, reportFile: PreviewFixtures.reportFile, failure: nil,
                                                hasALinkSetAside: true, isShowingTheOtherApps: true),
                                   named: "report-with-the-other-apps-shown")
    }

    func testTheReportOfARehearsal() throws {
        try render(.rehearsalReport(PreviewFixtures.reportOfARehearsal, reportFile: PreviewFixtures.rehearsalFile, failure: nil),
                   named: "rehearsal-report")
        try render(.rehearsalReport(PreviewFixtures.reportOfARehearsalWithNoInvitation, reportFile: PreviewFixtures.rehearsalFile,
                                    failure: nil),
                   named: "rehearsal-report-with-no-invitation")
        try render(.rehearsalReport(PreviewFixtures.reportOfARehearsal, reportFile: nil, failure: PreviewFixtures.reportNotSaved),
                   named: "rehearsal-report-not-saved")
    }

    func testRemoval() throws {
        try ScreenRendering.render(RemovalScreen(), named: "removal")
    }
}
