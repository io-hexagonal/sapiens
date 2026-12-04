// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class NotCoveredByTheMachineTests: XCTestCase {
    private let everythingInView = MachineEnvironment(canReadKeyboardFocus: true, canCountInput: true, canReadWhetherWindowsHideFromCapture: true, canReadSoundInputs: true,
                           canReadCameras: true, displayCount: 1, isMirrored: false, isVirtualMachine: false)

    func testAMachineWithEverythingInViewLeavesNothingUncovered() throws {
        XCTAssertEqual(try everythingInView.notCoveredByTheMachine(), [])
    }

    func testTheMachinesConditionsAreInTheCoresLiveWords() throws {
        var machine = everythingInView
        machine.displayCount = 2
        machine.isVirtualMachine = true
        XCTAssertEqual(try machine.notCoveredByTheMachine(), [
            BlindSpot(what: "A second display", detail: "Connected. What it shows cannot be known."),
            BlindSpot(what: "A virtual machine", detail: "Sapiens is running inside one, so programs on the host computer are out of view."),
        ])
    }

    func testKeyboardFocusIsLeftToItsOwnRow() throws {
        var machine = everythingInView
        machine.canReadKeyboardFocus = false
        XCTAssertEqual(try machine.notCoveredByTheMachine(), [])
    }

    func testWhetherWindowsHideFromCaptureIsLeftToItsOwnRow() throws {
        var machine = everythingInView
        machine.canReadWhetherWindowsHideFromCapture = false
        XCTAssertEqual(try machine.notCoveredByTheMachine(), [])
    }
}
