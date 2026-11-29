// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class SealedReportWordingTests: XCTestCase {
    private let wording = SealedReportWording(invitation: .example())
    private let mail = ReportMailWording(invitation: .example())
    private let everyStateOfSending = [ReportSending.notAskedFor, .draftOpened, .noDraftOnThisMac]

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
        XCTAssertTrue(wording.howToSendItByHand(.noDraftOnThisMac).contains("dana.okafor@northwind.example"))
    }

    func testSendingByHandIsAlwaysOfferedForACandidateWhoseMailIsNotInAMailApp() {
        for sending in [ReportSending.notAskedFor, .draftOpened] {
            XCTAssertEqual(wording.howToSendItByHand(sending), "Or attach the saved file to an email to that address yourself.")
            XCTAssertTrue(wording.howItIsSent(sending).contains("dana.okafor@northwind.example"), "the address the by-hand line refers to")
        }
    }

    func testNoWordOfTheseSaysWhatTheReportFound() {
        let everything = [wording.whoCanOpenIt, mail.subject, mail.body(attaching: "", openedOn: URL(fileURLWithPath: "/"))]
            + everyStateOfSending.flatMap { [wording.howItIsSent($0), wording.howToSendItByHand($0)] }
        for words in everything {
            XCTAssertNil(words.range(of: "finding", options: .caseInsensitive), words)
        }
    }
}
