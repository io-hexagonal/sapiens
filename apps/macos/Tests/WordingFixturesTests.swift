// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class WordingFixturesTests: XCTestCase {
    private struct InvitationWords: Decodable {
        struct RefusalInWords: Decodable, Equatable {
            let whatIsWrong: String
            let whatToDo: String
        }

        let forTheInvitationIn: String
        let policyInWords: [String: String]
        let howTheReportTravels: String
        let declineAdvice: String
        let linkRefusals: [String: RefusalInWords]
    }

    private struct ReportSendingWords: Decodable {
        struct Mail: Decodable {
            let subject: String
            let body: String
        }

        struct TitleOnOneLine: Decodable {
            let title: String
            let subject: String
        }

        struct SecondReportOfTheSameDay: Decodable {
            let placeAmongReportsOfTheSameName: Int
            let savedAs: String
        }

        struct TitleWithWhatAFileNameCannotHold: Decodable {
            let title: String
            let savedAs: String
        }

        let forTheInvitationIn: String
        let startedAt: String
        let savedAs: String
        let reportPage: String
        let howItEnded: [String: String]
        let afterTheSession: [String: String]
        let whoCanOpenIt: String
        let howToSendItByHand: String
        let mail: Mail
        let aTitleIsPutOnOneLine: TitleOnOneLine
        let aTitleWithWhatAFileNameCannotHold: TitleWithWhatAFileNameCannotHold
        let aTitleThatStartsWithADot: TitleWithWhatAFileNameCannotHold
        let aSecondReportOfTheSameDay: SecondReportOfTheSameDay
    }

    private func wordsOfSendingTheReport() throws -> ReportSendingWords {
        try JSONDecoder().decode(ReportSendingWords.self, from: SharedFixtures.wording("report-sending.json"))
    }

    private func words() throws -> InvitationWords {
        try JSONDecoder().decode(InvitationWords.self, from: SharedFixtures.wording("invitation.json"))
    }

    private func invitation() throws -> Invitation {
        try JSONDecoder().decode(Invitation.self, from: SharedFixtures.format("invitation.json"))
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

    func testWhatTheCandidateIsToldAboutTheEndedSessionAndItsReportIsWhatTheWindowsHostSays() throws {
        let words = try wordsOfSendingTheReport()
        let wording = SealedReportWording(invitation: try invitation())
        XCTAssertEqual(words.forTheInvitationIn, "core/fixtures/formats/invitation.json")
        XCTAssertEqual(words.howItEnded, [EndedBy.schedule.rawValue: CoverageWording.howItEnded(.schedule),
                                          EndedBy.candidate.rawValue: CoverageWording.howItEnded(.candidate)])
        XCTAssertEqual(wording.whoCanOpenIt, words.whoCanOpenIt)
        XCTAssertEqual(wording.howToSendItByHand(.noDraftOnThisMac), words.howToSendItByHand)
        XCTAssertEqual(ReportFiles.fileName(of: .example(title: try invitation().title, startedAt: words.startedAt)), words.savedAs)
        XCTAssertEqual(ReportFiles.fileName(of: .example(title: words.aTitleWithWhatAFileNameCannotHold.title, startedAt: words.startedAt)),
                       words.aTitleWithWhatAFileNameCannotHold.savedAs)
        XCTAssertEqual(ReportFiles.fileName(of: .example(title: words.aTitleThatStartsWithADot.title, startedAt: words.startedAt)),
                       words.aTitleThatStartsWithADot.savedAs)
        XCTAssertEqual(ReportFiles.fileName(of: .example(title: try invitation().title, startedAt: words.startedAt),
                                            placeAmongReportsOfTheSameName: words.aSecondReportOfTheSameDay.placeAmongReportsOfTheSameName),
                       words.aSecondReportOfTheSameDay.savedAs)
    }

    func testWhatIsSaidAfterTheSessionIsWhatTheWindowsHostSays() throws {
        let secondsTheFixtureSaysWereObserved = 140
        XCTAssertEqual(try wordsOfSendingTheReport().afterTheSession, [
            "observedAndHowItEnded": CoverageWording.observed(seconds: secondsTheFixtureSaysWereObserved, endedBy: .schedule),
            "everythingWasCovered": CoverageWording.everythingWasCovered,
            "notCovered": CoverageWording.notCovered,
        ])
    }

    func testTheMailThatCarriesTheReportIsWordedAsTheWindowsHostWordsIt() throws {
        let words = try wordsOfSendingTheReport()
        let mail = ReportMailWording(invitation: try invitation())
        XCTAssertEqual(mail.subject, words.mail.subject)
        XCTAssertEqual(mail.body(attaching: words.savedAs, openedOn: try XCTUnwrap(URL(string: words.reportPage))), words.mail.body)
        XCTAssertEqual(ReportMailWording(invitation: .example(title: words.aTitleIsPutOnOneLine.title)).subject,
                       words.aTitleIsPutOnOneLine.subject)
    }
}
