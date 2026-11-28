// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class WordingFixturesTests: XCTestCase {
    private struct InvitationWords: Decodable {
        struct RefusalInWords: Decodable, Equatable {
            let whatIsWrong: String
            let whatToDo: String
        }

        let forTheInvitationIn: String
        let whatIsObserved: [String: [String]]
        let whatIsNeverRead: [String]
        let policyInWords: [String: String]
        let howTheReportTravels: String
        let declineAdvice: String
        let linkRefusals: [String: RefusalInWords]
    }

    private struct EvidenceWords: Decodable, Equatable {
        let notProofLine: String
        let nothingFound: String
        let notCovered: String
    }

    private func words() throws -> InvitationWords {
        try JSONDecoder().decode(InvitationWords.self, from: SharedFixtures.wording("invitation.json"))
    }

    private func invitation() throws -> Invitation {
        try JSONDecoder().decode(Invitation.self, from: SharedFixtures.format("invitation.json"))
    }

    func testWhatIsObservedAtEachLevelAndWhatIsNeverReadAreTheWordsTheSiteShows() throws {
        let words = try words()
        XCTAssertEqual(words.whatIsObserved, [
            "standard": InvitationWording.whatIsObserved(at: .standard), "full": InvitationWording.whatIsObserved(at: .full),
        ])
        XCTAssertEqual(words.whatIsNeverRead, InvitationWording.whatIsNeverRead)
    }

    func testEveryPolicyIsPutInTheWordsTheSiteShows() throws {
        let policies: [Policy] = [.notAllowed, .allowedIfDisclosed, .allowed]
        XCTAssertEqual(try words().policyInWords,
                       Dictionary(uniqueKeysWithValues: policies.map { ($0.rawValue, InvitationWording.inWords($0)) }))
    }

    func testHowTheReportTravelsAndHowToDeclineAreTheSentencesTheSiteShows() throws {
        let words = try words()
        XCTAssertEqual(words.forTheInvitationIn, "core/fixtures/formats/invitation.json")
        XCTAssertEqual(InvitationWording(invitation: try invitation()).howTheReportTravels, words.howTheReportTravels)
        XCTAssertEqual(DeclineWording.advice(for: try invitation()), words.declineAdvice)
    }

    func testARefusedLinkIsPutInTheSitesWordsExceptWhatIsWrongWithALinkThatCarriesNone() throws {
        let inTheSitesWords = try words().linkRefusals
        let reasons: [LinkRefusalReason] = [.missing, .unreadable, .unknownVersion, .invalid]
        for reason in reasons {
            let site = try XCTUnwrap(inTheSitesWords[reason.rawValue])
            let app = LinkRefusalWording(LinkRefusal(reason: reason, problems: []))
            XCTAssertEqual(app.whatToDo, site.whatToDo, reason.rawValue)
            if reason != .missing { XCTAssertEqual(app.whatIsWrong, site.whatIsWrong, reason.rawValue) }
        }
    }

    func testTheNotProofLineAndTheLabelsOfAQuietAppAndOfWhatWasNotCoveredAreTheWordsTheSiteShows() throws {
        XCTAssertEqual(try JSONDecoder().decode(EvidenceWords.self, from: SharedFixtures.wording("evidence.json")),
                       EvidenceWords(notProofLine: LiveEvidenceWording.notProofLine, nothingFound: LiveEvidenceWording.nothingFound,
                                     notCovered: LiveEvidenceWording.notCovered))
    }
}
