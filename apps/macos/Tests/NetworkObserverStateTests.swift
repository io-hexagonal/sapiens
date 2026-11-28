// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class NetworkObserverStateTests: XCTestCase {
    private typealias Facts = NetworkExtensionFacts

    private let systemExtensionError = { (code: Int) in Facts.SystemError(domain: "OSSystemExtensionErrorDomain", code: code) }

    private func read(_ edit: (inout Facts) -> Void = { _ in }) -> Facts {
        var facts = Facts(bundledVersion: "5", hasBeenRead: true)
        edit(&facts)
        return facts
    }

    private func on(_ edit: (inout Facts) -> Void = { _ in }) -> Facts {
        read {
            $0.activatedVersion = "5"
            $0.isFilterConfigured = true
            $0.isFilterEnabled = true
            edit(&$0)
        }
    }

    private func state(_ facts: Facts, isInTheApplicationsFolder: Bool = true, isTranslocated: Bool = false) -> NetworkObserverState {
        NetworkObserverState(facts: facts, isInTheApplicationsFolder: isInTheApplicationsFolder, isTranslocated: isTranslocated)
    }

    func testNothingIsSaidUntilTheSystemHasBeenAsked() {
        XCTAssertEqual(state(Facts(bundledVersion: "5")), .checking)
        XCTAssertEqual(state(read { $0.isActivating = true }), .checking)
    }

    func testAnAppOutsideTheApplicationsFolderCannotSetItUpWhateverTheSystemSaid() {
        XCTAssertEqual(state(on(), isInTheApplicationsFolder: false), .cannotBeSetUp(.notInApplications))
        XCTAssertEqual(state(on(), isInTheApplicationsFolder: false, isTranslocated: true), .cannotBeSetUp(.translocated))
        XCTAssertEqual(state(Facts(), isTranslocated: true), .cannotBeSetUp(.translocated))
    }

    func testAMacWithNoExtensionAndNoFilterIsNotSetUp() {
        XCTAssertEqual(state(read()), .notSetUp)
    }

    func testAnExtensionApprovedButWithNoFilterYetIsNotSetUp() {
        XCTAssertEqual(state(read { $0.activatedVersion = "5" }), .notSetUp)
    }

    func testAnExtensionWaitingForApprovalIsSeenAsWaitingAfterARelaunch() {
        XCTAssertEqual(state(read { $0.isAwaitingUserApproval = true }), .awaitingApproval)
    }

    func testAnExtensionBeingActivatedThatNeedsApprovalAsksForItBeforeAnythingIsRead() {
        XCTAssertEqual(state(Facts(bundledVersion: "5", isActivating: true, isAwaitingUserApproval: true)), .awaitingApproval)
    }

    func testTheFilterAskingForConsentWaitsForTheCandidate() {
        XCTAssertEqual(state(read {
            $0.activatedVersion = "5"
            $0.isAskingForFilterConsent = true
        }), .awaitingFilterConsent)
    }

    func testThisBuildsExtensionWithItsFilterOnIsOn() {
        XCTAssertEqual(state(on()), .on)
    }

    func testAnExtensionFromAnEarlierBuildIsNotSetUpForThisOne() {
        XCTAssertEqual(state(on { $0.activatedVersion = "4" }), .notSetUp)
    }

    func testAFilterOrAnExtensionSwitchedOffInSystemSettingsIsSwitchedOff() {
        XCTAssertEqual(state(on { $0.isFilterEnabled = false }), .switchedOff)
        XCTAssertEqual(state(read { $0.isSwitchedOffInSystemSettings = true }), .switchedOff)
    }

    func testAFilterTheCandidateDidNotAllowIsRefused() {
        XCTAssertEqual(state(read {
            $0.activatedVersion = "5"
            $0.filterFailure = .permissionDenied
        }), .refused)
    }

    func testAnyOtherFilterFailureCannotBeSetUpAndKeepsItsError() {
        let error = Facts.SystemError(domain: "NEFilterErrorDomain", code: 6)
        XCTAssertEqual(state(read { $0.filterFailure = .other(error) }),
                       .cannotBeSetUp(.unexpected(domain: "NEFilterErrorDomain", code: 6)))
    }

    func testAnExtensionThatFinishesAfterARestartWaitsForTheRestart() {
        XCTAssertEqual(state(read { $0.isAwaitingRestart = true }), .awaitingRestart)
    }

    func testEachActivationErrorIsTheObstacleItNames() {
        let failures: [(Facts.ActivationFailure.Reason, Int, NetworkObserverState)] = [
            (.unsupportedParentBundleLocation, 3, .cannotBeSetUp(.notInApplications)),
            (.missingEntitlement, 2, .cannotBeSetUp(.notPermittedOnThisMac(domain: "OSSystemExtensionErrorDomain", code: 2))),
            (.codeSignatureInvalid, 8, .cannotBeSetUp(.notPermittedOnThisMac(domain: "OSSystemExtensionErrorDomain", code: 8))),
            (.validationFailed, 9, .cannotBeSetUp(.notPermittedOnThisMac(domain: "OSSystemExtensionErrorDomain", code: 9))),
            (.forbiddenBySystemPolicy, 10, .cannotBeSetUp(.notPermittedOnThisMac(domain: "OSSystemExtensionErrorDomain", code: 10))),
            (.other, 1, .cannotBeSetUp(.unexpected(domain: "OSSystemExtensionErrorDomain", code: 1))),
        ]
        for (reason, code, expected) in failures {
            let failure = Facts.ActivationFailure(reason: reason, error: systemExtensionError(code))
            XCTAssertEqual(state(read { $0.activationFailure = failure }), expected, "\(reason)")
        }
    }

    func testAnActivationErrorOutweighsWhatWasReadBeforeIt() {
        let failure = Facts.ActivationFailure(reason: .validationFailed, error: systemExtensionError(9))
        XCTAssertEqual(state(on { $0.activationFailure = failure }),
                       .cannotBeSetUp(.notPermittedOnThisMac(domain: "OSSystemExtensionErrorDomain", code: 9)))
    }
}
