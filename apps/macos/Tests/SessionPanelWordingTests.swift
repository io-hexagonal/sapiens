// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class SessionPanelWordingTests: XCTestCase {
    private let startedAt = Date(timeIntervalSince1970: 1_796_378_400)
    private let network = BlindSpot(what: "Network connections", detail: "Not observed at the Standard level.")
    private let display = BlindSpot(what: "A second display", detail: "Connected. What it shows cannot be known.")

    private func rows(_ screen: Screen, _ coverage: LiveCoverage = LiveCoverage()) -> [SessionPanelWording.Row] {
        SessionPanelWording(screen: screen, coverage: coverage).rows(locale: Locale(identifier: "en_GB"), timeZone: TimeZone(identifier: "UTC")!)
    }

    private func statusLine(_ screen: Screen) -> String? {
        SessionPanelWording(screen: screen, coverage: LiveCoverage()).statusLine
    }

    func testOutsideASessionThePanelSaysInOneLineWhereTheCandidateIs() {
        XCTAssertEqual(statusLine(.noInvitation(failure: nil)), "No session")
        XCTAssertEqual(statusLine(.invited(.example())), "Invited by Dana Okafor at Northwind")
        XCTAssertEqual(statusLine(.gettingReady(.example(), failure: nil)), "Getting ready for Dana Okafor at Northwind")
        XCTAssertEqual(statusLine(.linkRefused(LinkRefusal(reason: .missing, problems: []), earlierInvitation: nil)), "No session")
    }

    func testWhileObservingThereIsNoStatusLineButALiveLabel() {
        let session = Screen.session(.example(), startedAt: startedAt, endsAt: startedAt + 2700, hasALinkSetAside: false)
        XCTAssertNil(statusLine(session))
        XCTAssertEqual(SessionPanelWording(screen: session, coverage: LiveCoverage()).liveLabel, "Session running")
        XCTAssertEqual(SessionPanelWording(screen: .rehearsal(nil, startedAt: startedAt), coverage: LiveCoverage()).liveLabel, "Rehearsal")
        XCTAssertNil(SessionPanelWording(screen: .invited(.example()), coverage: LiveCoverage()).liveLabel)
    }

    func testASessionSaysWhoItIsForWhenItEndsAndWhatIsNotCoveredAndNothingAboutApps() {
        let coverage = LiveCoverage(notCovered: [network, display], notCoveredInTheFirstSecond: [network])
        XCTAssertEqual(rows(.session(.example(), startedAt: startedAt, endsAt: startedAt + 2700, hasALinkSetAside: false), coverage), [
            .init(key: "For", value: "Dana Okafor at Northwind"),
            .init(key: "Ends at", value: "10:45"),
            .init(key: "Not covered", value: "Network connections"),
            .init(key: "", value: "A second display", isNew: true),
        ])
    }

    func testARehearsalIsForNobodyAndHasNoEnd() {
        XCTAssertEqual(rows(.rehearsal(nil, startedAt: startedAt)), [
            .init(key: "For", value: "Nobody"),
            .init(key: "Not covered", value: "Nothing"),
        ])
    }
}
