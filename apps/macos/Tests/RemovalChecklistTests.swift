// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class RemovalChecklistTests: XCTestCase {
    func testARowIsShownOnlyForWhatIsThere() {
        XCTAssertEqual(RemovalChecklist.rows(of: Removal.Progress()).map(\.subject), ["Accessibility"])
        XCTAssertEqual(RemovalChecklist.rows(of: Removal.Progress(hasReports: true, hasTheNetworkObserver: true)).map(\.subject),
                       ["Your reports", "Network observer", "Reports and rehearsals", "Accessibility"])
    }

    func testTheReportsOfferACopyUntilOneIsKept() {
        let offered = RemovalChecklist.rows(of: Removal.Progress(hasReports: true))[0]
        XCTAssertEqual(offered.state, .action("Keep a copy", .keepACopy))
        XCTAssertEqual(offered.mark, .toDo)

        let kept = RemovalChecklist.rows(of: Removal.Progress(hasReports: true, copy: .kept))[0]
        XCTAssertEqual(kept.state, .said("Kept"))
        XCTAssertEqual(kept.mark, .done)

        let notMade = RemovalChecklist.rows(of: Removal.Progress(hasReports: true, copy: .notMade(reason: "full")))[0]
        XCTAssertEqual(notMade.state, .action("Keep a copy", .keepACopy))
        XCTAssertEqual(notMade.reason, "The copy could not be made. Try another place.")
        XCTAssertEqual(RemovalChecklist.details(of: Removal.Progress(hasReports: true, copy: .notMade(reason: "full"))), ["full"])
    }

    func testAnAppThatCouldNotMoveItselfAsksToBeDraggedToTheBin() {
        let rows = RemovalChecklist.rows(of: Removal.Progress(whatStayed: [.app(reason: "in use")]))
        XCTAssertEqual(rows.first, RemovalChecklist.Row(mark: .toDo, subject: "Sapiens", reason: "Drag Sapiens to the Bin.",
                                                        state: .action("Show in Finder", .showAppInFinder)))
    }

    func testAccessibilityIsAlwaysTheCandidatesToRemove() {
        XCTAssertEqual(RemovalChecklist.rows(of: Removal.Progress()).last?.state, .said("Yours to remove"))
        XCTAssertEqual(RemovalChecklist.rows(of: Removal.Progress(whatStayed: [.app(reason: "in use")])).last?.subject, "Accessibility")
    }
}
