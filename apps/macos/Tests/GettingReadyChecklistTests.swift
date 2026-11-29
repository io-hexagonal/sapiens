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

    func testABuildThatCarriesNoNetworkObserverSaysTheReportWillNoteIt() throws {
        let row = try networkRow(.cannotBeSetUp(.notInThisBuild))
        XCTAssertEqual(row.mark, .notCovered)
        XCTAssertEqual(row.state, .said("Will be noted"))
        XCTAssertEqual(row.guidance,
                       "This version of Sapiens does not observe connections, so which services apps contact will not be seen. The report says so.")
        XCTAssertEqual(row.steps, [])
    }

    func testOnceTheNetworkObserverHasSeenAConnectionTheRowSaysItIsWorking() throws {
        let row = try XCTUnwrap(Checklist.rows(at: .full, from: facts {
            $0.networkObserver = .on
            $0.hasSeenTheNetworkObserverAtWork = true
        }).first { $0.subject == "Network observer" })
        XCTAssertEqual(row.mark, .done)
        XCTAssertEqual(row.state, .said("Ready"))
        XCTAssertEqual(row.guidance, "It has just seen a connection, so it is working.")
        XCTAssertTrue(row.everyGuidanceItMayShow.contains("Waiting to see a first connection, which shows that it works."))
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

    private func progress(_ row: Checklist.Row) -> [Checklist.Step.Progress] {
        row.steps.map(\.progress)
    }

    func testTheNetworkObserverShowsTheThreeStepsInOrder() throws {
        XCTAssertEqual(try networkRow(.notSetUp).steps.map(\.words),
                       ["Move Sapiens to Applications", "Allow the extension in System Settings", "Allow filtering when macOS asks"])
    }

    func testEachNetworkObserverStateSaysWhatMacOSWaitsForAndTheOneThingToDo() throws {
        let path = "System Settings › General › Login Items & Extensions › Network Extensions"
        let expected: [(NetworkObserverState, ChecklistMarkKind, Checklist.State, [Checklist.Step.Progress], String?, Bool)] = [
            (.checking, .toDo, .said("Checking"), [.done, .toCome, .toCome], nil, false),
            (.notSetUp, .toDo, .action("Set up", .setUpNetworkObserver), [.done, .current, .toCome],
             "macOS will ask you to allow it in System Settings, with your password.", false),
            (.awaitingApproval, .toDo, .action("Open System Settings", .openNetworkExtensionSettings), [.done, .current, .toCome],
             "macOS is waiting for you to allow it. In \(path), turn on Sapiens, then click Done. macOS asks for your password.", true),
            (.extensionSwitchedOff, .toDo, .action("Open System Settings", .openNetworkExtensionSettings), [.done, .current, .toCome],
             "It was switched off. In \(path), turn on Sapiens, then click Done.", true),
            (.awaitingRestart, .toDo, .said("Restart to finish"), [.done, .current, .toCome],
             "macOS finishes setting it up when the Mac restarts.", false),
            (.awaitingFilterConsent, .toDo, .said("Waiting for you"), [.done, .done, .current],
             "macOS is waiting for you to allow filtering. In its alert, “Sapiens” Would Like to Filter Network Content, click Allow.", true),
            (.refused, .toDo, .action("Ask again", .allowFiltering), [.done, .done, .current],
             "Filtering was not allowed, so connections will not be observed. Ask again, then click Allow.", false),
            (.filterSwitchedOff, .toDo, .action("Turn on again", .allowFiltering), [.done, .done, .current],
             "Filtering was switched off in System Settings. Turn it on again, then click Allow if macOS asks.", true),
            (.on, .done, .said("Ready"), [.done, .done, .done], "Waiting to see a first connection, which shows that it works.", false),
        ]
        for (state, mark, said, steps, guidance, checksAgain) in expected {
            let row = try networkRow(state)
            XCTAssertEqual(row.mark, mark, "\(state)")
            XCTAssertEqual(row.state, said, "\(state)")
            XCTAssertEqual(row.reason, "So Sapiens can see which app contacts which service. It never looks inside a connection.", "\(state)")
            XCTAssertEqual(progress(row), steps, "\(state)")
            XCTAssertEqual(row.guidance, guidance, "\(state)")
            XCTAssertEqual(row.quietAction, checksAgain ? Checklist.QuietAction(title: "Check again", action: .checkAgain) : nil, "\(state)")
            XCTAssertEqual(row.details, [], "\(state)")
        }
    }

    func testEveryNetworkObserverStateReservesRoomForTheGuidanceOfEveryOther() throws {
        let states: [NetworkObserverState] = [.checking, .notSetUp, .awaitingApproval, .extensionSwitchedOff, .awaitingRestart,
                                              .awaitingFilterConsent, .refused, .filterSwitchedOff, .on, .cannotBeSetUp(.notInApplications),
                                              .cannotBeSetUp(.unexpected(domain: "NEFilterErrorDomain", code: 6))]
        let rows = try states.map(networkRow)
        for row in rows {
            XCTAssertEqual(row.everyGuidanceItMayShow, rows[0].everyGuidanceItMayShow)
            if let guidance = row.guidance { XCTAssertTrue(row.everyGuidanceItMayShow.contains(guidance), guidance) }
        }
    }

    func testAMacThatCannotRunTheObserverNotesItAndKeepsTheErrorBehindDetails() throws {
        let row = try networkRow(.cannotBeSetUp(.notPermittedOnThisMac(domain: "OSSystemExtensionErrorDomain", code: 8)))
        XCTAssertEqual(row.mark, .notCovered)
        XCTAssertEqual(row.state, .said("Will be noted"))
        XCTAssertEqual(row.guidance, "It cannot be set up on this Mac, so which services apps contact will not be observed.")
        XCTAssertEqual(row.steps, [])
        XCTAssertEqual(row.details, ["OSSystemExtensionErrorDomain 8"])
    }

    func testAnUnexpectedFailureSaysWhereOtherAppsContentFiltersAreListedWithoutGuessingThatOneIsInTheWay() throws {
        let row = try networkRow(.cannotBeSetUp(.unexpected(domain: "NEFilterErrorDomain", code: 6)))
        XCTAssertEqual(row.details, ["NEFilterErrorDomain 6",
                                     "Content filters of other apps, such as VPN and security apps, are listed in System Settings › Network."])
    }

    func testOutsideTheApplicationsFolderTheMoveIsTheFirstStepOfTheNetworkObserver() {
        for obstacle in [NetworkObserverObstacle.notInApplications, .inAReadOnlyPlace] {
            let rows = Checklist.rows(at: .full, from: facts { $0.networkObserver = .cannotBeSetUp(obstacle) })
            XCTAssertEqual(rows.map(\.subject), ["Accessibility", "Screen & System Audio Recording", "Network observer", "Not a virtual machine"])
            XCTAssertEqual(rows[2].state, .action("Move to Applications", .moveToApplications))
            XCTAssertEqual(progress(rows[2]), [.current, .toCome, .toCome])
            XCTAssertEqual(rows[2].guidance, "macOS runs the network observer only for an app in the Applications folder.")
        }
    }

    func testTheMoveSaysTheSameOnTheRowAsOnTheFirstScreen() {
        let progresses: [MoveToApplications.Progress] = [.notStarted, .moving, .failed(.notPermitted(reason: "NSCocoaErrorDomain 513")),
                                                         .movedButNotReopened]
        for moving in progresses {
            let row = Checklist.rows(at: .full, from: facts {
                $0.networkObserver = .cannotBeSetUp(.inAReadOnlyPlace)
                $0.isInAReadOnlyPlace = true
            }, moving: moving)[2]
            let wording = MoveToApplicationsWording(progress: moving, isInAReadOnlyPlace: true)
            XCTAssertEqual(row.guidance, wording.sentence, "\(moving)")
            XCTAssertEqual(row.details, wording.details, "\(moving)")
        }
    }

    func testAMoveThatFailedOffersToShowSapiensInFinder() {
        let row = Checklist.rows(at: .full, from: facts { $0.networkObserver = .cannotBeSetUp(.notInApplications) },
                                 moving: .failed(.notCopied(reason: "NSCocoaErrorDomain 4")))[2]
        XCTAssertEqual(row.state, .action("Show in Finder", .showAppInFinder))
        XCTAssertEqual(row.details, ["NSCocoaErrorDomain 4"])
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
