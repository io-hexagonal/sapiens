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

    private func state(_ facts: Facts, isInTheApplicationsFolder: Bool = true, isInAReadOnlyPlace: Bool = false) -> NetworkObserverState {
        NetworkObserverState(facts: facts, isInTheApplicationsFolder: isInTheApplicationsFolder, isInAReadOnlyPlace: isInAReadOnlyPlace)
    }

    private func sapiens(_ version: String, isEnabled: Bool = false, isAwaitingUserApproval: Bool = false,
                         isUninstalling: Bool = false) -> Facts.ExtensionInTheSystem {
        Facts.ExtensionInTheSystem(bundleVersion: version, isEnabled: isEnabled, isAwaitingUserApproval: isAwaitingUserApproval,
                                   isUninstalling: isUninstalling)
    }

    private func relaunchedReading(_ extensions: [Facts.ExtensionInTheSystem], _ edit: (inout Facts) -> Void = { _ in }) -> Facts {
        var facts = Facts(bundledVersion: "5")
        edit(&facts)
        facts.take(extensions)
        return facts
    }

    func testNothingIsSaidUntilTheSystemHasBeenAsked() {
        XCTAssertEqual(state(Facts(bundledVersion: "5")), .checking)
        XCTAssertEqual(state(read { $0.isActivating = true }), .checking)
    }

    func testABuildThatCarriesNoNetworkObserverSaysSoWhereverItIsAndWhateverTheSystemSaid() {
        XCTAssertEqual(state(Facts()), .cannotBeSetUp(.notInThisBuild))
        XCTAssertEqual(state(Facts(hasBeenRead: true), isInTheApplicationsFolder: false, isInAReadOnlyPlace: true),
                       .cannotBeSetUp(.notInThisBuild))
        XCTAssertFalse(NetworkObserverState.cannotBeSetUp(.notInThisBuild).waitsForTheCandidate)
    }

    func testAnAppOutsideTheApplicationsFolderCannotSetItUpWhateverTheSystemSaid() {
        XCTAssertEqual(state(on(), isInTheApplicationsFolder: false), .cannotBeSetUp(.notInApplications))
        XCTAssertEqual(state(on(), isInTheApplicationsFolder: false, isInAReadOnlyPlace: true), .cannotBeSetUp(.inAReadOnlyPlace))
        XCTAssertEqual(state(Facts(bundledVersion: "5"), isInAReadOnlyPlace: true), .cannotBeSetUp(.inAReadOnlyPlace))
    }

    func testAMacWithNoExtensionAndNoFilterIsNotSetUp() {
        XCTAssertEqual(state(read()), .notSetUp)
    }

    func testAnExtensionAllowedWhoseFilterIsNotYetEnabledWaitsForTheCandidateToAllowFiltering() {
        XCTAssertEqual(state(read { $0.activatedVersion = "5" }), .awaitingFilterConsent)
        XCTAssertEqual(state(relaunchedReading([sapiens("5", isEnabled: true)])), .awaitingFilterConsent)
    }

    func testAnActivationRequestThatNeedsTheCandidatesApprovalWaitsForApprovalAndIsNotChecking() {
        XCTAssertEqual(state(Facts(bundledVersion: "5", isActivating: true, isAwaitingUserApproval: true)), .awaitingApproval)
        XCTAssertEqual(state(read {
            $0.isActivating = true
            $0.isAwaitingUserApproval = true
        }), .awaitingApproval)
    }

    func testAnExtensionActivatedAndWaitingForTheUserIsSeenAsWaitingForApprovalAfterARelaunch() {
        XCTAssertEqual(state(relaunchedReading([sapiens("5", isAwaitingUserApproval: true)])), .awaitingApproval)
        XCTAssertEqual(state(relaunchedReading([sapiens("4", isEnabled: true), sapiens("5", isAwaitingUserApproval: true)])),
                       .awaitingApproval)
        XCTAssertEqual(state(read { $0.isAwaitingUserApproval = true }), .awaitingApproval)
    }

    func testReadingTheSystemsExtensionsLeavesOutOnesBeingUninstalledAndPrefersThisBuild() {
        let reading = relaunchedReading([sapiens("4", isEnabled: true), sapiens("5", isEnabled: true), sapiens("3", isUninstalling: true)])
        XCTAssertEqual(reading.activatedVersion, "5")
        XCTAssertTrue(reading.hasBeenRead)
        XCTAssertFalse(reading.isAwaitingUserApproval)
        XCTAssertFalse(reading.isSwitchedOffInSystemSettings)
        XCTAssertEqual(relaunchedReading([sapiens("3", isAwaitingUserApproval: true, isUninstalling: true)]).isAwaitingUserApproval, false)
    }

    func testNoExtensionInTheSystemIsNotSetUp() {
        XCTAssertEqual(state(relaunchedReading([])), .notSetUp)
    }

    func testFilteringIsAskedForOnceTheExtensionIsAllowedAndOnlyThen() {
        XCTAssertTrue(relaunchedReading([sapiens("5", isEnabled: true)]).waitsToAskForFilterConsent)
        XCTAssertFalse(relaunchedReading([sapiens("5", isAwaitingUserApproval: true)]).waitsToAskForFilterConsent)
        XCTAssertFalse(relaunchedReading([sapiens("4", isEnabled: true)]).waitsToAskForFilterConsent)
        XCTAssertFalse(relaunchedReading([sapiens("5", isEnabled: true)]) { $0.isFilterConfigured = true }.waitsToAskForFilterConsent)
        XCTAssertFalse(relaunchedReading([sapiens("5", isEnabled: true)]) { $0.isAskingForFilterConsent = true }.waitsToAskForFilterConsent)
        XCTAssertFalse(relaunchedReading([sapiens("5", isEnabled: true)]) { $0.filterFailure = .permissionDenied }.waitsToAskForFilterConsent)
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

    func testAFilterSwitchedOffIsToldApartFromAnExtensionSwitchedOff() {
        XCTAssertEqual(state(on { $0.isFilterEnabled = false }), .filterSwitchedOff)
        XCTAssertEqual(state(read { $0.isSwitchedOffInSystemSettings = true }), .extensionSwitchedOff)
        XCTAssertEqual(state(relaunchedReading([sapiens("5")])), .extensionSwitchedOff)
    }

    func testTheStatesTheCandidateCanStillChangeAreTheOnesThatWaitForThem() {
        let waiting: [NetworkObserverState] = [.notSetUp, .awaitingApproval, .awaitingFilterConsent, .extensionSwitchedOff, .filterSwitchedOff,
                                               .refused, .awaitingRestart, .cannotBeSetUp(.notInApplications), .cannotBeSetUp(.inAReadOnlyPlace)]
        let notWaiting: [NetworkObserverState] = [.checking, .on, .cannotBeSetUp(.notPermittedOnThisMac(domain: "OSSystemExtensionErrorDomain", code: 8)),
                                                  .cannotBeSetUp(.unexpected(domain: "NEFilterErrorDomain", code: 6))]
        for state in waiting { XCTAssertTrue(state.waitsForTheCandidate, "\(state)") }
        for state in notWaiting { XCTAssertFalse(state.waitsForTheCandidate, "\(state)") }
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
