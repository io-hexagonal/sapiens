// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class InvitationWordingEmphasisTests: XCTestCase {
    func testOnlyAPolicyThatForbidsAIToolsEmphasisesAWordAndItIsNot() {
        XCTAssertEqual(InvitationWording.sentence(for: .notAllowed).emphasised, "not")
        XCTAssertEqual(InvitationWording.sentence(for: .allowedIfDisclosed).emphasised, "")
        XCTAssertEqual(InvitationWording.sentence(for: .allowed).emphasised, "")
    }

    func testTheEmphasisedSentenceSaysWhatThePlainSentenceSays() {
        for policy in [Policy.notAllowed, .allowedIfDisclosed, .allowed] {
            XCTAssertEqual(InvitationWording.sentence(for: policy).plain, InvitationWording.inWords(policy))
        }
        XCTAssertEqual(InvitationWording.sentence(for: .notAllowed).followed(by: "Then this.").plain, "AI tools are not allowed. Then this.")
    }
}
