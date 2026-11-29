// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class SessionStartQuestionTests: XCTestCase {
    private let britain = Locale(identifier: "en_GB")
    private let utc = TimeZone(identifier: "UTC") ?? .gmt
    private let scheduledStart = Date(timeIntervalSince1970: 1_796_378_400)

    private func question(level: ObservationLevel = .full, minutesFromTheStart minutes: Double = 0,
                          _ networkObserver: NetworkObserverState) -> SessionStartQuestion? {
        let wording = SessionStartWording(invitation: .example(minutes: 45, level: level), now: scheduledStart.addingTimeInterval(minutes * 60),
                                          locale: britain, timeZone: utc)
        return SessionStartQuestion.before(wording, networkObserver: networkObserver)
    }

    func testOnTimeWithTheNetworkObserverOnItStartsWithoutAsking() {
        XCTAssertNil(question(.on))
    }

    func testAtTheStandardLevelTheNetworkObserverIsNeverAskedAbout() {
        XCTAssertNil(question(level: .standard, .awaitingApproval))
    }

    func testAtTheFullLevelWithoutTheNetworkObserverItAsksAndSaysWhatTheReportWillSay() {
        for state: NetworkObserverState in [.notSetUp, .awaitingApproval, .awaitingFilterConsent, .refused, .extensionSwitchedOff,
                                            .filterSwitchedOff, .awaitingRestart, .cannotBeSetUp(.notInApplications)] {
            XCTAssertEqual(question(state), SessionStartQuestion(title: "Start without the network observer?",
                                                                 body: "The report will say that network connections were not covered.",
                                                                 start: "Start without it"), "\(state)")
        }
    }

    func testAnObserverThatCannotBeSetUpOnThisMacIsAlreadyNotedAndNotAskedAbout() {
        XCTAssertNil(question(.cannotBeSetUp(.notPermittedOnThisMac(domain: "OSSystemExtensionErrorDomain", code: 8))))
        XCTAssertNil(question(.checking))
    }

    func testFarFromTheScheduleItAsksAboutTheScheduleAsBefore() {
        XCTAssertEqual(question(minutesFromTheStart: -24 * 60, .on),
                       SessionStartQuestion(title: "The interview starts tomorrow",
                                            body: "It is on Friday 4 December at 10:00, your time. An invitation can be used once. "
                                                + "If you start now, there will be no session left for the interview.",
                                            start: "Start now anyway"))
    }

    func testFarFromTheScheduleAndWithoutTheNetworkObserverOneQuestionSaysBoth() {
        let asked = question(minutesFromTheStart: -24 * 60, .awaitingApproval)
        XCTAssertEqual(asked?.title, "The interview starts tomorrow")
        XCTAssertEqual(asked?.start, "Start now anyway")
        XCTAssertTrue(asked?.body.hasSuffix(
            "The network observer is not on, so the report will say that network connections were not covered.") ?? false)
    }

    func testReturnKeepsTheCandidateOnGettingReady() {
        XCTAssertEqual(question(.awaitingApproval)?.keep, "Not now")
    }
}
