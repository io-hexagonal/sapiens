// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI
import XCTest

@MainActor
final class GettingReadyScreenRenders: XCTestCase {
    private let secondDisplay = BlindSpot(what: "A second display", detail: "Connected. What it shows cannot be known.")
    private let virtualMachine = BlindSpot(what: "A virtual machine",
                                           detail: "Sapiens is running inside one, so programs on the host computer are out of view.")

    private func render(_ invitation: Invitation, failure: SessionEngine.Failure? = nil, readiness: ReadinessFacts,
                        moving: MoveToApplications.Progress = .notStarted, named name: String) throws {
        try ScreenRendering.render(SessionWindow(screen: .gettingReady(invitation, failure: failure), readiness: readiness,
                                                 coverage: PreviewFixtures.coverageBeforeTheFirstSecond, moving: moving),
                                   named: name)
    }

    private func granted(_ edit: (inout ReadinessFacts) -> Void = { _ in }) -> ReadinessFacts {
        var facts = ReadinessFacts(canReadKeyboardFocus: true, canReadWhetherWindowsHideFromCapture: true, networkObserver: .on)
        edit(&facts)
        return facts
    }

    func testGettingReadyAtTheStandardLevel() throws {
        let standard = PreviewFixtures.invitation(level: .standard)
        try render(standard, readiness: ReadinessFacts(), named: "getting-ready-standard-first-time")
        try render(standard, readiness: ReadinessFacts(hasAskedForAccessibility: true, hasAskedForScreenRecording: true,
                                                       notCoveredByTheMachine: [secondDisplay]),
                   named: "getting-ready-standard-asked-with-a-second-display")
        try render(standard, readiness: granted(), named: "getting-ready-standard-ready")
        try render(standard, readiness: granted {
            $0.isVirtualMachine = true
            $0.notCoveredByTheMachine = [virtualMachine]
        }, named: "getting-ready-standard-virtual-machine")
    }

    func testGettingReadyAtTheFullLevel() throws {
        let full = PreviewFixtures.invitation(level: .full)
        let states: [(NetworkObserverState, String)] = [
            (.checking, "checking"), (.notSetUp, "not-set-up"), (.awaitingApproval, "awaiting-approval"),
            (.awaitingFilterConsent, "awaiting-filter-consent"), (.on, "on"), (.extensionSwitchedOff, "extension-switched-off"), (.filterSwitchedOff, "filter-switched-off"), (.refused, "refused"),
            (.awaitingRestart, "awaiting-restart"),
            (.cannotBeSetUp(.notPermittedOnThisMac(domain: "OSSystemExtensionErrorDomain", code: 8)), "cannot-be-set-up"),
            (.cannotBeSetUp(.notInApplications), "not-in-applications"),
            (.cannotBeSetUp(.unexpected(domain: "NEFilterErrorDomain", code: 6)), "unexpected-failure"),
        ]
        for (state, name) in states {
            try render(full, readiness: granted { $0.networkObserver = state }, named: "getting-ready-full-\(name)")
        }
    }

    func testMovingToApplicationsAtTheFullLevel() throws {
        let full = PreviewFixtures.invitation(level: .full)
        let outside = granted {
            $0.networkObserver = .cannotBeSetUp(.notInApplications)
            $0.isInTheApplicationsFolder = false
        }
        let onADiskImage = granted {
            $0.networkObserver = .cannotBeSetUp(.inAReadOnlyPlace)
            $0.isInAReadOnlyPlace = true
        }
        try render(full, readiness: onADiskImage, named: "getting-ready-full-on-a-disk-image")
        try render(full, readiness: outside, moving: .moving, named: "getting-ready-full-moving")
        try render(full, readiness: outside, moving: .failed(.notPermitted(reason: "NSCocoaErrorDomain 513")),
                   named: "getting-ready-full-move-not-permitted")
        try render(full, readiness: outside, moving: .failed(.notCopied(reason: "NSCocoaErrorDomain 4")), named: "getting-ready-full-move-failed")
        try render(full, readiness: outside, moving: .movedButNotReopened, named: "getting-ready-full-moved-but-not-reopened")
    }

    func testGettingReadyAfterAFailure() throws {
        try render(PreviewFixtures.invitation(), failure: PreviewFixtures.sessionNotBegun, readiness: granted(),
                   named: "getting-ready-session-not-begun")
        try render(PreviewFixtures.invitation(), failure: .sessionEndedWithoutReport(reason: "The evidence rules refused the request"),
                   readiness: granted(), named: "getting-ready-session-ended-without-report")
        try render(PreviewFixtures.invitation(), failure: PreviewFixtures.rehearsalEndedWithoutReport, readiness: granted(),
                   named: "getting-ready-rehearsal-ended-without-report")
    }

    func testConfirmingAStart() throws {
        let invitation = PreviewFixtures.invitation(level: .full)
        let farAhead = SessionStartWording(invitation: invitation, now: invitation.startsAtDate?.addingTimeInterval(-24 * 60 * 60) ?? .now)
        let questions: [(NetworkObserverState, SessionStartWording, String)] = [
            (.on, farAhead, "getting-ready-start-session-confirmation"),
            (.awaitingApproval, SessionStartWording(invitation: invitation, now: invitation.startsAtDate ?? .now),
             "getting-ready-start-without-the-network-observer"),
            (.awaitingApproval, farAhead, "getting-ready-start-early-without-the-network-observer"),
        ]
        for (networkObserver, wording, name) in questions {
            let reason = try XCTUnwrap(ReasonToAskBeforeStarting.aSession(of: wording.invitation, at: wording.now,
                                                                          networkObserver: networkObserver))
            try ScreenRendering.render(StartSessionConfirmation(question: SessionStartQuestion(asking: reason, in: wording)), named: name)
        }
    }
}
