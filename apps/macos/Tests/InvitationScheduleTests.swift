// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class InvitationScheduleTests: XCTestCase {
    private struct LengthTheCoreGives: Decodable {
        let secondsASessionLasts: Int
    }

    func testTheEndOfTheScheduleShownBeforeASessionIsTheLengthTheCoreGivesTheInvitation() throws {
        let start = Date(timeIntervalSince1970: 1_800_000_000)
        for minutes in [5, 45, 480] {
            let link = try Invitation.example(minutes: minutes).asLink()
            let request = try JSONEncoder().encode(["link": link])
            let length = try CoreCall.reply(to: request) { sapiens_invitation_from_link($0, $1) }.read(LengthTheCoreGives.self)
            XCTAssertEqual(Invitation.example(minutes: minutes).momentTheMinutesRunOut(startedAt: start).timeIntervalSince(start),
                           TimeInterval(length.secondsASessionLasts), "\(minutes) minutes")
        }
    }
}
