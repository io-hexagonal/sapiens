// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class GettingReadyChecklistTests: XCTestCase {
    private typealias Checklist = GettingReadyChecklist

    private let secondDisplay = BlindSpot(what: "A second display", detail: "Connected. What it shows cannot be known.")
    private let virtualMachine = BlindSpot(what: "A virtual machine",
                                           detail: "Sapiens is running inside one, so programs on the host computer are out of view.")

    private func facts(_ edit: (inout ReadinessFacts) -> Void = { _ in }) -> ReadinessFacts {
        var facts = ReadinessFacts(canReadKeyboardFocus: true, canReadWhetherWindowsHideFromCapture: true, networkObserver: .on)
        edit(&facts)
        return facts
    }

    private func subjects(at level: ObservationLevel, _ facts: ReadinessFacts) -> [String] {
        Checklist.rows(at: level, from: facts).map(\.subject)
    }

    private func networkRow(_ state: NetworkObserverState) throws -> Checklist.Row {
        try XCTUnwrap(Checklist.rows(at: .full, from: facts { $0.networkObserver = state }).first { $0.subject == "Network observer" })
    }

    func testTheStandardLevelHasNoNetworkRow() {
        let expected = ["Accessibility", "Screen & System Audio Recording", "Not a virtual machine"]
        XCTAssertEqual(subjects(at: .standard, facts()), expected)
        XCTAssertEqual(subjects(at: .standard, facts { $0.networkObserver = .notSetUp }), expected)
    }

    func testTheFullLevelAddsTheNetworkObserverAfterThePermissions() {
        XCTAssertEqual(subjects(at: .full, facts()),
                       ["Accessibility", "Screen & System Audio Recording", "Network observer", "Not a virtual machine"])
    }

    func testAGrantedScreenRecordingIsDoneAndSaysItIsUsedOnlyToLearnWhichWindowsHide() {
        XCTAssertEqual(Checklist.rows(at: .standard, from: facts())[1],
                       Checklist.Row(mark: .done, subject: "Screen & System Audio Recording",
                                     reason: "Only so macOS tells Sapiens truthfully which windows hide from screen sharing. "
                                         + "Sapiens never captures the screen or reads what is on it.",
                                     state: .said("Granted")))
    }

    func testScreenRecordingNotYetGrantedOffersToGrantItAndOnceAskedSaysWhereToTurnItOn() {
        let before = Checklist.rows(at: .standard, from: facts { $0.canReadWhetherWindowsHideFromCapture = false })[1]
        let after = Checklist.rows(at: .standard, from: facts {
            $0.canReadWhetherWindowsHideFromCapture = false
            $0.hasAskedForScreenRecording = true
        })[1]
        XCTAssertEqual(before.mark, .toDo)
        XCTAssertEqual(before.state, .action("Grant", .askForScreenRecording))
        XCTAssertFalse(before.reason.contains("System Settings"))
        XCTAssertTrue(after.reason.hasSuffix(
            "In System Settings › Privacy & Security › Screen & System Audio Recording, turn on Sapiens, then let macOS reopen it."))
        XCTAssertEqual(before.everyReasonItMayShow, [before.reason, after.reason])
    }

    func testEachPermissionIsAskedForApartFromTheOther() {
        let rows = Checklist.rows(at: .standard, from: facts { $0.canReadKeyboardFocus = false })
        XCTAssertEqual(rows[0].state, .action("Grant", .askForAccessibility))
        XCTAssertEqual(rows[1].state, .said("Granted"))
    }

    func testAGrantedAccessibilityIsDoneAndSaysWhyItWasNeeded() {
        XCTAssertEqual(Checklist.rows(at: .standard, from: facts())[0],
                       Checklist.Row(mark: .done, subject: "Accessibility",
                                     reason: "So Sapiens can tell which app has keyboard focus. It does not read what is in the app.",
                                     state: .said("Granted")))
    }

    func testAccessibilityNotYetGrantedOffersToGrantIt() {
        let row = Checklist.rows(at: .standard, from: facts { $0.canReadKeyboardFocus = false })[0]
        XCTAssertEqual(row.mark, .toDo)
        XCTAssertEqual(row.state, .action("Grant", .askForAccessibility))
        XCTAssertFalse(row.reason.contains("System Settings"))
    }

    func testOnceAskedAccessibilitySaysWhereToTurnItOnAndReservesRoomForItFromTheStart() {
        let before = Checklist.rows(at: .standard, from: facts { $0.canReadKeyboardFocus = false })[0]
        let after = Checklist.rows(at: .standard, from: facts {
            $0.canReadKeyboardFocus = false
            $0.hasAskedForAccessibility = true
        })[0]
        XCTAssertTrue(after.reason.hasSuffix("In System Settings › Privacy & Security › Accessibility, turn on Sapiens."))
        XCTAssertEqual(before.everyReasonItMayShow, [before.reason, after.reason])
    }

    func testEachNetworkObserverStateHasItsMarkStateAndAddition() throws {
        let why = "So Sapiens can see which app contacts which service. It never looks inside a connection."
        let expected: [(NetworkObserverState, ChecklistMarkKind, Checklist.State, String?)] = [
            (.checking, .toDo, .said("Checking"), nil),
            (.notSetUp, .toDo, .action("Set up", .setUpNetworkObserver), "macOS will ask for your password."),
            (.awaitingApproval, .toDo, .action("Open System Settings", .openNetworkExtensionSettings),
             "In System Settings › General › Login Items & Extensions › Network Extensions, turn on Sapiens."),
            (.awaitingFilterConsent, .toDo, .said("Allow it"), "macOS asks to let Sapiens filter network content. Choose Allow."),
            (.on, .done, .said("Ready"), "Rehearse to see it working."),
            (.extensionSwitchedOff, .toDo, .action("Open System Settings", .openNetworkExtensionSettings), "It was switched off in System Settings."),
            (.filterSwitchedOff, .toDo, .action("Turn on again", .allowFiltering), "It was switched off in System Settings."),
            (.refused, .toDo, .action("Set up", .setUpNetworkObserver), "Filtering was not allowed, so connections will not be observed."),
            (.awaitingRestart, .toDo, .said("Restart to finish"), "macOS finishes setting it up when the Mac restarts."),
        ]
        for (state, mark, said, addition) in expected {
            let row = try networkRow(state)
            XCTAssertEqual(row.mark, mark, "\(state)")
            XCTAssertEqual(row.state, said, "\(state)")
            XCTAssertEqual(row.reason, [why, addition].compactMap { $0 }.joined(separator: " "), "\(state)")
            XCTAssertEqual(row.details, [], "\(state)")
        }
    }

    func testEveryNetworkObserverStateReservesRoomForTheReasonOfEveryOther() throws {
        let states: [NetworkObserverState] = [.checking, .notSetUp, .awaitingApproval, .awaitingFilterConsent, .on, .extensionSwitchedOff, .filterSwitchedOff, .refused,
                                              .awaitingRestart, .cannotBeSetUp(.unexpected(domain: "NEFilterErrorDomain", code: 6))]
        let rows = try states.map(networkRow)
        let reasons = Set(rows.map(\.reason))
        for row in rows {
            XCTAssertEqual(Set(row.everyReasonItMayShow), reasons, "\(row.state)")
        }
    }

    func testAMacThatCannotRunTheObserverNotesItAndKeepsTheErrorBehindDetails() throws {
        for obstacle in [NetworkObserverObstacle.notPermittedOnThisMac(domain: "OSSystemExtensionErrorDomain", code: 8),
                         .unexpected(domain: "OSSystemExtensionErrorDomain", code: 8)] {
            let row = try networkRow(.cannotBeSetUp(obstacle))
            XCTAssertEqual(row.mark, .notCovered)
            XCTAssertEqual(row.state, .said("Will be noted"))
            XCTAssertTrue(row.reason.hasSuffix("It cannot be set up on this Mac, so which services apps contact will not be observed."))
            XCTAssertFalse(row.reason.contains("8"))
            XCTAssertEqual(row.details, ["OSSystemExtensionErrorDomain 8"])
        }
    }

    func testOutsideTheApplicationsFolderTheFullLevelAsksToMoveSapiensInsteadOfTheNetworkRow() {
        for obstacle in [NetworkObserverObstacle.notInApplications, .inAReadOnlyPlace] {
            let rows = Checklist.rows(at: .full, from: facts { $0.networkObserver = .cannotBeSetUp(obstacle) })
            XCTAssertEqual(rows.map(\.subject), ["Accessibility", "Screen & System Audio Recording", "Where Sapiens is", "Not a virtual machine"])
            XCTAssertEqual(rows[2].state, .action("Show in Finder", .showAppInFinder))
        }
    }

    func testEachConditionOfTheMachineIsARowInTheCoresWords() {
        let rows = Checklist.rows(at: .standard, from: facts { $0.notCoveredByTheMachine = [secondDisplay] })
        XCTAssertEqual(rows[2], Checklist.Row(mark: .notCovered, subject: "A second display",
                                              reason: "Connected. What it shows cannot be known.", state: .said("Will be noted")))
        XCTAssertEqual(rows.map(\.subject), ["Accessibility", "Screen & System Audio Recording", "A second display", "Not a virtual machine"])
    }

    func testAVirtualMachineIsSaidOnceByTheCoreAndNotAsFine() {
        let rows = Checklist.rows(at: .standard, from: facts {
            $0.isVirtualMachine = true
            $0.notCoveredByTheMachine = [virtualMachine]
        })
        XCTAssertEqual(rows.map(\.subject), ["Accessibility", "Screen & System Audio Recording", "A virtual machine"])
    }
}
