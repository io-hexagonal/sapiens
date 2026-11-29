// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class RemovalChecklistTests: XCTestCase {
    func testARowIsShownOnlyForWhatIsThere() {
        XCTAssertEqual(RemovalChecklist.rows(of: Removal.Progress()).map(\.subject), ["Accessibility", "Screen & System Audio Recording"])
        XCTAssertEqual(RemovalChecklist.rows(of: Removal.Progress(hasReports: true, hasTheNetworkObserver: true)).map(\.subject),
                       ["Your reports", "Network observer", "Reports and rehearsals", "Accessibility", "Screen & System Audio Recording"])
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

    func testThePermissionsAreAlwaysTheCandidatesToRemove() {
        let permissions = ["Accessibility", "Screen & System Audio Recording"]
        for progress in [Removal.Progress(), Removal.Progress(whatStayed: [.app(reason: "in use")])] {
            let rows = RemovalChecklist.rows(of: progress).suffix(2)
            XCTAssertEqual(rows.map(\.subject), permissions)
            XCTAssertEqual(rows.map(\.state), [.said("Yours to remove"), .said("Yours to remove")])
        }
    }
}
