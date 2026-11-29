// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class WhatHappensNextTests: XCTestCase {
    private let britain = Locale(identifier: "en_GB")
    private let scheduledStart = Date(timeIntervalSince1970: 1_796_378_400)

    private func steps(at level: ObservationLevel, minutesFromTheStart minutes: Double = -3 * 60) -> [WhatHappensNext.Step] {
        WhatHappensNext(invitation: .example(minutes: 45, level: level), now: scheduledStart.addingTimeInterval(minutes * 60),
                        locale: britain).steps
    }

    func testTheStepsAreGettingReadyRehearsingAndStarting() {
        XCTAssertEqual(steps(at: .standard).map(\.title), ["Get ready", "Rehearse if you like", "Start when the interview does"])
    }

    func testOnlyTheFullLevelSaysThatTheNetworkObserverIsAskedFor() {
        XCTAssertEqual(steps(at: .standard).first?.detail,
                       "macOS asks you to allow Accessibility and Screen & System Audio Recording for Sapiens. "
                           + "The next screen says why for each.")
        XCTAssertEqual(steps(at: .full).first?.detail,
                       "macOS asks you to allow Accessibility and Screen & System Audio Recording for Sapiens. "
                           + "Then the network observer, with your password. The next screen says why for each.")
    }

    func testBeforeTheInterviewTheLastStepSaysHowFarAwayItIs() {
        XCTAssertEqual(steps(at: .standard).last?.detail,
                       "The interview starts in 3 hours. The session can run for 45 minutes, and you can end it at any time.")
    }

    func testOnceTheInterviewHasStartedTheLastStepSaysOnlyHowLongItCanRun() {
        XCTAssertEqual(steps(at: .standard, minutesFromTheStart: 5).last?.detail,
                       "The session can run for 45 minutes, and you can end it at any time.")
    }
}
