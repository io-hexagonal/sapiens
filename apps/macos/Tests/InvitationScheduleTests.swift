// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class InvitationScheduleTests: XCTestCase {
    func testTheEndOfTheScheduleShownBeforeASessionIsTheLengthTheCoreGivesTheInvitation() throws {
        let start = Date(timeIntervalSince1970: 1_800_000_000)
        for minutes in [5, 45, 480] {
            let length = try Invitation.reply(toLink: Invitation.example(minutes: minutes).asLink()).read(Invitation.LinkReply.self)
            XCTAssertEqual(Invitation.example(minutes: minutes).momentTheMinutesRunOut(startedAt: start).timeIntervalSince(start),
                           TimeInterval(length.secondsASessionLasts), "\(minutes) minutes")
        }
    }
}
