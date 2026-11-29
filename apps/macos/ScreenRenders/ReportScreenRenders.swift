// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI
import XCTest

@MainActor
final class ReportScreenRenders: XCTestCase {
    private func render(_ screen: Screen, named name: String) throws {
        try ScreenRendering.render(SessionWindow(screen: screen, readiness: PreviewFixtures.readiness,
                                                 coverage: PreviewFixtures.coverageBeforeTheFirstSecond),
                                   named: name)
    }

    func testTheReportOfASession() throws {
        let report = ReportTheCandidateSees(of: PreviewFixtures.reportOfASession)
        try render(.report(report, reportFile: PreviewFixtures.reportFile, failure: nil, hasALinkSetAside: false), named: "report")
        try render(.report(ReportTheCandidateSees(of: PreviewFixtures.reportOfAStandardSession), reportFile: PreviewFixtures.reportFile, failure: nil,
                           hasALinkSetAside: false),
                   named: "report-at-the-standard-level")
        try render(.report(report, reportFile: PreviewFixtures.reportFile, failure: nil, hasALinkSetAside: true),
                   named: "report-with-a-link-set-aside")
        try render(.report(report, reportFile: nil, failure: PreviewFixtures.reportNotSaved, hasALinkSetAside: true),
                   named: "report-not-saved")
    }

    func testTheReportOfASessionWhenNoEmailDraftCouldBeOpened() throws {
        try ScreenRendering.render(ReportScreen(report: ReportTheCandidateSees(of: PreviewFixtures.reportOfASession), reportFile: PreviewFixtures.reportFile,
                                                failure: nil, hasALinkSetAside: false, sending: .noDraftOnThisMac),
                                   named: "report-without-an-email-draft")
    }

    func testTheReportOfASessionAfterItsEmailDraftWasOpened() throws {
        try ScreenRendering.render(ReportScreen(report: ReportTheCandidateSees(of: PreviewFixtures.reportOfASession), reportFile: PreviewFixtures.reportFile,
                                                failure: nil, hasALinkSetAside: false, sending: .draftOpened),
                                   named: "report-with-its-email-draft-opened")
    }

    func testTheReportOfARehearsal() throws {
        try render(.rehearsalReport(ReportTheCandidateSees(of: PreviewFixtures.reportOfARehearsal), reportFile: PreviewFixtures.rehearsalFile, failure: nil),
                   named: "rehearsal-report")
        try render(.rehearsalReport(ReportTheCandidateSees(of: PreviewFixtures.reportOfARehearsalWithNoInvitation), reportFile: PreviewFixtures.rehearsalFile,
                                    failure: nil),
                   named: "rehearsal-report-with-no-invitation")
        try render(.rehearsalReport(ReportTheCandidateSees(of: PreviewFixtures.reportOfARehearsal), reportFile: nil, failure: PreviewFixtures.reportNotSaved),
                   named: "rehearsal-report-not-saved")
    }
}
