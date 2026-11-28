// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class InvitationWordingTests: XCTestCase {
    private let britain = Locale(identifier: "en_GB")
    private let utc = TimeZone(identifier: "UTC") ?? .gmt

    func testTheAskerLineNamesTheInterviewerAndTheCompany() {
        let wording = InvitationWording(invitation: .example())
        XCTAssertEqual(wording.askerLine, "Dana Okafor at Northwind is asking")
        XCTAssertEqual(wording.whoIsAsking, "Dana Okafor at Northwind")
        XCTAssertEqual(wording.policyLeadIn, "Northwind's policy for this interview:")
    }

    func testTheScheduleIsSaidInTheCandidatesOwnTimeFromTheStartToWhenTheMinutesRunOut() {
        let wording = InvitationWording(invitation: .example(minutes: 45))
        XCTAssertEqual(wording.titleAndSchedule(locale: britain, timeZone: utc),
                       "Senior engineer interview. Friday 4 December, 10:00 to 10:45, your time.")
        XCTAssertEqual(wording.titleAndSchedule(locale: britain, timeZone: TimeZone(identifier: "Europe/Berlin") ?? utc),
                       "Senior engineer interview. Friday 4 December, 11:00 to 11:45, your time.")
    }

    func testOnlyTheFullLevelSaysThatTheServicesAppsContactAreObserved() {
        XCTAssertFalse(InvitationWording.whatIsObserved(at: .standard).contains { $0.contains("services") })
        XCTAssertEqual(InvitationWording.whatIsObserved(at: .full).last,
                       "Which services apps contact, once you approve it with your password")
    }

    func testALinkThatCarriesNoInvitationIsSaidInTheAppsOwnWords() {
        XCTAssertEqual(LinkRefusalWording(LinkRefusal(reason: .missing, problems: [])).whatIsWrong,
                       "The link that opened Sapiens did not carry an invitation.")
    }
}
