// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class SealedReportWordingTests: XCTestCase {
    private let wording = SealedReportWording(invitation: .example())
    private let mail = ReportMailWording(invitation: .example())
    private let everyStateOfSending = [ReportSending.notAskedFor, .draftOpened, .noDraftOnThisMac]

    func testTheCandidateIsToldTheReportIsSealedForTheInterviewerAndCannotBeReadHere() {
        XCTAssertEqual(wording.whoCanOpenIt,
                       "The report is sealed so that only Dana Okafor can open it. You cannot read it, and a changed file does not open.")
    }

    func testBeforeSendingTheCandidateIsToldWhatTheButtonOpensAndThatTheyPressSend() {
        XCTAssertEqual(wording.howItIsSent(.notAskedFor),
                       "Send the report opens an email to dana.okafor@northwind.example with the report attached. You press Send there.")
    }

    func testAfterTheDraftOpenedTheCandidateIsToldThatItOpenedAndThatItIsNotSentYet() {
        XCTAssertEqual(wording.howItIsSent(.draftOpened),
                       "An email to dana.okafor@northwind.example was opened with the report attached. It is sent when you press Send there.")
        XCTAssertNotEqual(wording.howItIsSent(.draftOpened), wording.howItIsSent(.notAskedFor))
    }

    func testWithoutAnEmailDraftTheCandidateIsToldSoAndGivenTheAddressAndWhatToAttach() {
        XCTAssertEqual(wording.howItIsSent(.noDraftOnThisMac), "No email draft could be opened on this Mac.")
        XCTAssertEqual(wording.howToSendItByHand(.noDraftOnThisMac),
                       "Attach the saved file to an email to dana.okafor@northwind.example yourself.")
    }

    func testSendingByHandIsAlwaysOfferedForACandidateWhoseMailIsNotInAMailApp() {
        for sending in [ReportSending.notAskedFor, .draftOpened] {
            XCTAssertEqual(wording.howToSendItByHand(sending), "Or attach the saved file to an email to that address yourself.")
            XCTAssertTrue(wording.howItIsSent(sending).contains("dana.okafor@northwind.example"), "the address the by-hand line refers to")
        }
    }

    func testTheDraftSaysWhatToDoBeforeItGivesThePageAndWhatHappensInAnotherBrowser() throws {
        let reportPage = try XCTUnwrap(URL(string: "https://sapiens.example/report/"))
        XCTAssertEqual(mail.body(attaching: "Senior engineer interview 2026-12-04.sapiens", openedOn: reportPage), """
        The Sapiens report of my session for Senior engineer interview is attached, as Senior engineer interview 2026-12-04.sapiens. \
        It is sealed so that only you can open it.

        To read it, open the page below in the browser you made the invitation in, and choose the attached file there. \
        In any other browser the page asks for the reading key you saved when you made the invitation.

        https://sapiens.example/report/
        """)
    }

    func testNoWordOfTheseSaysWhatTheReportFound() {
        let everything = [wording.whoCanOpenIt, mail.subject, mail.body(attaching: "", openedOn: URL(fileURLWithPath: "/"))]
            + everyStateOfSending.flatMap { [wording.howItIsSent($0), wording.howToSendItByHand($0)] }
        for words in everything {
            XCTAssertNil(words.range(of: "finding", options: .caseInsensitive), words)
        }
    }
}
