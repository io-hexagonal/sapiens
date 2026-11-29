// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class InvitationCasesTests: XCTestCase {
    private struct SharedCase: Decodable {
        let `case`: String
        let set: [String: AnyJSON]?
        let remove: [String]?
        let link: String?
        let refusal: LinkRefusalReason?
    }

    private struct AnyJSON: Decodable {
        let value: Any

        init(from decoder: Decoder) throws {
            let single = try decoder.singleValueContainer()
            if single.decodeNil() {
                value = NSNull()
            } else if let number = try? single.decode(Int.self) {
                value = number
            } else {
                value = try single.decode(String.self)
            }
        }
    }

    private func link(of sharedCase: SharedCase, asSpecified: [String: Any]) throws -> String {
        if let link = sharedCase.link { return link }
        var document = asSpecified
        for (pointer, value) in sharedCase.set ?? [:] { document[String(pointer.dropFirst())] = value.value }
        for pointer in sharedCase.remove ?? [] { document[String(pointer.dropFirst())] = nil }
        return try "sapiens://invite/" + JSONSerialization.data(withJSONObject: document).base64url
    }

    func testEverySharedInvitationCaseIsRefusedForTheReasonTheCoreAndTheSiteGive() throws {
        let asSpecified = try XCTUnwrap(JSONSerialization.jsonObject(with: SharedFixtures.format("invitation.json")) as? [String: Any])
        let cases = try JSONDecoder().decode([SharedCase].self, from: SharedFixtures.format("invitation-cases.json"))
        XCTAssertTrue(cases.contains { $0.link != nil } && cases.contains { $0.refusal == .unknownVersion })
        for sharedCase in cases {
            let reason: LinkRefusalReason?
            do {
                _ = try Invitation(link: link(of: sharedCase, asSpecified: asSpecified))
                reason = nil
            } catch let refusal as LinkRefusal {
                reason = refusal.reason
            }
            XCTAssertEqual(reason, sharedCase.refusal, sharedCase.case)
        }
    }

    func testAnInvitationWhoseReportKeyIsNoPointOnTheCurveIsRefusedAsInvalidThoughTheCoreAcceptsIt() throws {
        let offTheCurve = (Data([4]) + Data(repeating: 1, count: 64)).base64url
        XCTAssertThrowsError(try Invitation(link: Invitation.example(reportKey: offTheCurve).asLink())) { error in
            XCTAssertEqual(error as? LinkRefusal, LinkRefusal(reason: .invalid, problems: ["reportKey is not a point on the curve P-256"]))
        }
        XCTAssertNoThrow(try Invitation(link: Invitation.example().asLink()))
    }
}
