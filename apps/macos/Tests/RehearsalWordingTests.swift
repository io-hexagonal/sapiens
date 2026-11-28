// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class RehearsalWordingTests: XCTestCase {
    private let startedAt = Date(timeIntervalSince1970: 1_796_378_400)

    func testHowMuchIsSeenCountsWholeMinutesAndNeverSeconds() {
        let seen = { (seconds: TimeInterval) in RehearsalWording.howMuchIsSeen(from: self.startedAt, to: self.startedAt + seconds) }
        XCTAssertEqual(seen(0), "From less than a minute of your computer as it is now.")
        XCTAssertEqual(seen(59), "From less than a minute of your computer as it is now.")
        XCTAssertEqual(seen(60), "From 1 minute of your computer as it is now.")
        XCTAssertEqual(seen(119), "From 1 minute of your computer as it is now.")
        XCTAssertEqual(seen(185), "From 3 minutes of your computer as it is now.")
    }

    func testAtTheFullLevelThePolicySaysThatAnyAIServiceContactedIsInTheReport() {
        let wording = RehearsalWording(invitation: .example(level: .full))
        XCTAssertEqual(wording.policyLeadIn, "Northwind's policy for this interview:")
        XCTAssertEqual(wording.policy, "AI tools are not allowed. Any AI service an app contacts during the session is in the report.")
    }

    func testAtTheStandardLevelThePolicyMakesNoClaimAboutServicesThatAreNotObserved() {
        XCTAssertEqual(RehearsalWording(invitation: .example(level: .standard)).policy, "AI tools are not allowed.")
    }

    func testWithNoInvitationThereIsNoPolicy() {
        let wording = RehearsalWording(invitation: nil)
        XCTAssertNil(wording.policyLeadIn)
        XCTAssertEqual(wording.policy, "There was no invitation, so there is no policy to compare it with.")
    }
}
