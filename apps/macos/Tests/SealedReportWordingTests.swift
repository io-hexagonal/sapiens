// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class SealedReportWordingTests: XCTestCase {
    private let wording = SealedReportWording(invitation: .example())
    private let mail = ReportMailWording(invitation: .example())

    func testTheCandidateIsToldTheReportIsSealedForTheInterviewerAndCannotBeReadHere() {
        XCTAssertEqual(wording.whoCanOpenIt,
                       "The report is sealed so that only Dana Okafor can open it. You cannot read it, and a changed file does not open.")
    }

    func testTheCandidateIsToldWhereTheEmailGoesAndThatTheySendIt() {
        XCTAssertEqual(wording.whereItGoes, "Sending it opens an email to dana.okafor@northwind.example, which you send yourself.")
    }

    func testWithoutAnEmailDraftTheCandidateIsToldTheAddressAndWhatToAttach() {
        XCTAssertEqual(wording.whatToDoWithoutAnEmailDraft,
                       "No email draft could be opened on this Mac. Attach the saved file to an email to dana.okafor@northwind.example yourself.")
    }

    func testTheDraftThatCarriesALinkSaysItIsSealedAndWhereToOpenIt() throws {
        let link = try XCTUnwrap(URL(string: "https://sapiens.example/report/#U0FQSUVOUw"))
        XCTAssertEqual(mail.body(carrying: link), """
        This link holds the Sapiens report of my session for Senior engineer interview. It is sealed, so that only you can open it:

        https://sapiens.example/report/#U0FQSUVOUw

        Open it in the browser you made the invitation in.
        """)
    }

    func testTheDraftThatCarriesTheFileNamesItAndThePageThatOpensIt() throws {
        let reportPage = try XCTUnwrap(URL(string: "https://sapiens.example/report/"))
        XCTAssertEqual(mail.body(attaching: "Senior engineer interview 2026-12-04.sapiens", openedOn: reportPage), """
        The Sapiens report of my session for Senior engineer interview is attached, as Senior engineer interview 2026-12-04.sapiens. \
        It is sealed, so that only you can open it.

        To read it, open this page in the browser you made the invitation in, and choose the attached file there:

        https://sapiens.example/report/
        """)
    }

    func testNoWordOfTheseSaysWhatTheReportFound() {
        let everything = [wording.whoCanOpenIt, wording.whereItGoes, wording.whatToDoWithoutAnEmailDraft, mail.subject,
                          mail.body(carrying: URL(fileURLWithPath: "/")), mail.body(attaching: "", openedOn: URL(fileURLWithPath: "/"))]
        for words in everything {
            XCTAssertNil(words.range(of: "finding", options: .caseInsensitive), words)
        }
    }
}
