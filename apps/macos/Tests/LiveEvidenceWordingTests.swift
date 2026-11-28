// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class LiveEvidenceWordingTests: XCTestCase {
    private func app(_ name: String, finding level: FindingLevel? = nil, flags: [String] = [], isUserFacing: Bool = true) -> AppEvidence {
        AppEvidence(name: name, usage: .activeUse, usageLabel: "In active use", reason: "", flags: flags,
                    finding: level.map { AIFinding(level: $0, label: "\($0)", evidence: []) }, surfaces: [], secondsByUsage: [],
                    isUserFacing: isUserFacing)
    }

    func testAppsWithAFindingComeMostSeriousFirstAndOtherwiseInTheCoresOrder() {
        let wording = LiveEvidenceWording(LiveEvidence(apps: [
            app("Code", finding: .aiUse), app("Notes"), app("Helper", finding: .hiddenAssistant), app("Browser", finding: .aiUse),
            app("Overlay", finding: .suspected),
        ]))
        XCTAssertEqual(wording.appsWithAFinding.map(\.name), ["Helper", "Overlay", "Code", "Browser"])
        XCTAssertEqual(wording.otherApps.map(\.name), ["Notes"])
    }

    func testAnAppWithFlagsAndNoFindingSaysThatTheFlagsAloneAreNotAFinding() {
        let wording = LiveEvidenceWording(LiveEvidence(apps: [
            app("Vault", flags: ["Has 1 window hidden from screen capture: screenshots and screen sharing will not show it."]),
        ]))
        XCTAssertEqual(wording.appsWithFlags.map(\.use),
                       ["Has 1 window hidden from screen capture: screenshots and screen sharing will not show it. That alone is not a finding."])
        XCTAssertTrue(wording.otherApps.isEmpty)
    }

    func testABackgroundProcessIsLeftOutUnlessItIsInsideAnAppItHasFlagsOrItHasAFinding() {
        let wording = LiveEvidenceWording(LiveEvidence(apps: [
            app("mdworker", isUserFacing: false), app("Code Helper", isUserFacing: false),
            app("syncd", flags: ["Working with no window on screen."], isUserFacing: false),
            app("agent", finding: .suspected, isUserFacing: false),
        ], appsSeenInsideAnAppBundle: ["Code Helper"]))
        XCTAssertEqual(wording.otherApps.map(\.name), ["Code Helper"])
        XCTAssertEqual(wording.appsWithFlags.map(\.name), ["syncd"])
        XCTAssertEqual(wording.appsWithAFinding.map(\.name), ["agent"])
    }

    func testTheOtherAppsAreCountedInWords() {
        XCTAssertEqual(LiveEvidenceWording(LiveEvidence(apps: [app("Notes")])).otherAppsInWords, "1 other app")
        XCTAssertEqual(LiveEvidenceWording(LiveEvidence(apps: [app("Notes"), app("Music"), app("Mail")])).otherAppsInWords, "3 other apps")
    }

    func testANotCoveredLineThatWasNotThereInTheFirstSecondIsNew() {
        let network = BlindSpot(what: "Network connections", detail: "Not observed at the Standard level.")
        let display = BlindSpot(what: "A second display", detail: "Connected. What it shows cannot be known.")
        let wording = LiveEvidenceWording(LiveEvidence(notCovered: [network, display], notCoveredInTheFirstSecond: [network]))
        XCTAssertEqual(wording.notCoveredLines.map(\.isNewSinceTheFirstSecond), [false, true])
        XCTAssertEqual(LiveEvidenceWording(LiveEvidence(notCovered: [display])).notCoveredLines.map(\.isNewSinceTheFirstSecond), [false],
                       "before the first second is known, nothing is new")
    }

    func testBeforeTheFirstSecondThereIsNothingToShow() {
        XCTAssertTrue(LiveEvidenceWording(LiveEvidence()).isEmpty)
        XCTAssertFalse(LiveEvidenceWording(LiveEvidence(apps: [app("Notes")])).isEmpty)
    }
}
