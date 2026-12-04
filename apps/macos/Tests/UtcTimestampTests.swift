// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class UtcTimestampTests: XCTestCase {
    private let tenOClock = Date(timeIntervalSince1970: 1_796_378_400)

    func testATimestampIsReadWithOrWithoutAFractionOfASecondAsTheCoreAcceptsIt() {
        XCTAssertEqual(UtcTimestamp.moment("2026-12-04T10:00:00Z"), tenOClock)
        XCTAssertEqual(UtcTimestamp.moment("2026-12-04T10:00:00.5Z"), tenOClock.addingTimeInterval(0.5))
        XCTAssertEqual(try XCTUnwrap(UtcTimestamp.moment("2026-12-04T10:00:00.123456789Z")).timeIntervalSince(tenOClock), 0.123, accuracy: 0.001)
    }

    func testWhatIsNotATimestampIsNoMoment() {
        XCTAssertNil(UtcTimestamp.moment("2026-12-04T10:00:00"))
        XCTAssertNil(UtcTimestamp.moment("soon"))
    }

    func testTheMomentWrittenIsReadBackAsItWas() {
        XCTAssertEqual(UtcTimestamp.of(tenOClock), "2026-12-04T10:00:00Z")
        XCTAssertEqual(UtcTimestamp.moment(UtcTimestamp.of(tenOClock)), tenOClock)
    }

    func testAnInvitationWhoseStartTheCoreAcceptsWithAFractionHasItsScheduleRead() throws {
        var fields = try XCTUnwrap(JSONSerialization.jsonObject(with: JSONEncoder().encode(Invitation.example())) as? [String: Any])
        fields["startsAt"] = "2026-12-04T10:00:00.5Z"
        let invitation = try JSONDecoder().decode(Invitation.self, from: JSONSerialization.data(withJSONObject: fields))
        XCTAssertEqual(try Invitation(link: invitation.asLink()).startsAtDate, tenOClock.addingTimeInterval(0.5))
    }
}
