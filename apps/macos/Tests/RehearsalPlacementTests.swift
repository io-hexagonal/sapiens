// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class RehearsalPlacementTests: XCTestCase {
    private func finding(_ level: FindingLevel, isWithinPolicy: Bool) -> SessionFinding {
        SessionFinding(level: level, label: "", isWithinPolicy: isWithinPolicy, evidence: [])
    }

    func testAFindingThePolicyAllowsWouldBeWithinIt() {
        XCTAssertEqual(RehearsalPlacement.of(finding(.aiUse, isWithinPolicy: true), under: .example(policy: .allowed)),
                       "This would be within Northwind's policy.")
    }

    func testAIUseThePolicyDoesNotAllowWouldBeOutsideItAndTheCandidateIsToldWhatTheyCanDo() {
        XCTAssertEqual(RehearsalPlacement.of(finding(.aiUse, isWithinPolicy: false), under: .example(policy: .notAllowed)),
                       "This would be outside Northwind's policy. You may want to turn it off, or tell Dana Okafor beforehand.")
    }

    func testAToolKeptOutOfSightIsNeverWithinAPolicyAtEitherLevel() {
        for level in [FindingLevel.suspected, .hiddenAssistant] {
            for policy in [Policy.notAllowed, .allowedIfDisclosed, .allowed] {
                XCTAssertEqual(RehearsalPlacement.of(finding(level, isWithinPolicy: false), under: .example(policy: policy)),
                               "A tool kept out of sight is never within a policy.", "\(level) under \(policy)")
            }
        }
    }

    func testWithNoInvitationNothingIsPlacedBecauseThereIsNoPolicy() {
        for level in FindingLevel.allCases {
            XCTAssertNil(RehearsalPlacement.of(finding(level, isWithinPolicy: false), under: nil))
        }
    }
}
