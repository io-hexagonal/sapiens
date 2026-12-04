// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class ScenarioTests: XCTestCase {
    private struct WhatAScenarioLeavesOut {
        let begin: Any
        let conclude: Any
        let snapshot: [String: Any]
        let environment: [String: Any]
        let origin: Any

        init() throws {
            let json = try XCTUnwrap(JSONSerialization.jsonObject(with: SharedFixtures.format("what-a-scenario-leaves-out.json")) as? [String: Any])
            let session = try XCTUnwrap(json["session"] as? [String: Any])
            begin = try XCTUnwrap(session["begin"])
            conclude = try XCTUnwrap(session["conclude"])
            snapshot = try XCTUnwrap(json["snapshot"] as? [String: Any])
            environment = try XCTUnwrap(json["environment"] as? [String: Any])
            origin = try XCTUnwrap(json["origin"])
        }
    }

    private struct Scenario {
        let name: String
        let oneRequestPerSecond: [Data]
        let origins: [String: Any]
        let originWhenTheScenarioGivesNone: Any
        let begin: Data
        let conclude: Data
        let expectedApps: [[String: Any]]
        let expectedNotCovered: [String]?
        let expectedOfTheReport: [String: Any]

        init(file: URL, leavingOut unstated: WhatAScenarioLeavesOut) throws {
            let json = try XCTUnwrap(JSONSerialization.jsonObject(with: Data(contentsOf: file)) as? [String: Any])
            name = try XCTUnwrap(json["name"] as? String)
            XCTAssertEqual(Set(json.keys).subtracting(["name", "description", "origins", "session", "steps", "loops", "expect"]), [],
                           "\(name): the scenario holds something this player does not know")
            origins = json["origins"] as? [String: Any] ?? [:]
            originWhenTheScenarioGivesNone = unstated.origin
            let expect = try XCTUnwrap(json["expect"] as? [String: Any])
            expectedApps = expect["apps"] as? [[String: Any]] ?? []
            expectedNotCovered = expect["notCovered"] as? [String]
            expectedOfTheReport = expect["sessionReport"] as? [String: Any] ?? [:]
            XCTAssertEqual(Set(expect.keys).subtracting(["apps", "notCovered", "sessionReport"]), [],
                           "\(name): an expectation this checker does not know")

            let session = json["session"] as? [String: Any] ?? [:]
            XCTAssertEqual(Set(session.keys).subtracting(["begin", "conclude"]), [],
                           "\(name): the session holds something this player does not know")
            begin = try JSONSerialization.data(withJSONObject: session["begin"] ?? unstated.begin)
            conclude = try JSONSerialization.data(withJSONObject: session["conclude"] ?? unstated.conclude)

            let steps = try XCTUnwrap(json["steps"] as? [[String: Any]])
            let loops = json["loops"] as? Int ?? 1
            var requests: [Data] = []
            for _ in 0..<loops {
                for step in steps {
                    let snapshot = unstated.snapshot
                        .merging(step["snapshot"] as? [String: Any] ?? [:]) { _, stated in stated }
                    let environment = unstated.environment
                        .merging(step["environment"] as? [String: Any] ?? [:]) { _, stated in stated }
                    XCTAssertEqual(Set(step.keys).subtracting(["repeat", "snapshot", "environment"]), [], "\(name): a step holds something this player does not know")
                    let request = try JSONSerialization.data(withJSONObject: ["snapshot": snapshot, "environment": environment])
                    requests += Array(repeating: request, count: step["repeat"] as? Int ?? 1)
                }
            }
            oneRequestPerSecond = requests
        }
    }

    private static let scenarioFolder = SharedFixtures.repositoryRoot.appendingPathComponent("core/fixtures/scenarios")

    private func scenarios() throws -> [Scenario] {
        let files = try FileManager.default.contentsOfDirectory(at: Self.scenarioFolder, includingPropertiesForKeys: nil)
            .filter { $0.pathExtension == "json" }
            .sorted { $0.lastPathComponent < $1.lastPathComponent }
        XCTAssertGreaterThanOrEqual(files.count, 10, "the scenarios are missing from \(Self.scenarioFolder.path)")
        let unstated = try WhatAScenarioLeavesOut()
        return try files.map { try Scenario(file: $0, leavingOut: unstated) }
    }

    private func play(_ scenario: Scenario) throws -> (lastSecond: EvidenceThisSecond, concluded: SessionReport) {
        let session = CoreSession(writtenBy: .example)
        try session.begin(json: scenario.begin)
        var evidence = EvidenceThisSecond(apps: [], notCovered: [], originsWanted: [])
        for request in scenario.oneRequestPerSecond {
            evidence = try session.observe(json: request)
            if !evidence.originsWanted.isEmpty {
                let answers = evidence.originsWanted.map { ($0, scenario.origins[$0] ?? scenario.originWhenTheScenarioGivesNone) }
                let origins = Dictionary(answers, uniquingKeysWith: { first, _ in first })
                evidence = try session.learn(json: JSONSerialization.data(withJSONObject: ["origins": origins]))
            }
        }
        return (evidence, try session.conclude(json: scenario.conclude).reportInFull())
    }

    private func matches(_ line: EvidenceLine, expected: [String: Any]) -> Bool {
        guard let seen = expected["seen"] as? String, line.seen.contains(seen) else { return false }
        let isTheMeasureAsStated = (expected["measure"] as? String).map { line.measure == $0 } ?? true
        let areTheServicesAsStated = (expected["services"] as? [String]).map { line.services == $0 } ?? true
        return isTheMeasureAsStated && areTheServicesAsStated
    }

    private func areMet(_ expected: [[String: Any]], by lines: [DeviceLine]) -> Bool {
        expected.count == lines.count && zip(expected, lines).allSatisfy { expected, line in
            guard Set(expected.keys).isSubset(of: ["seen", "measure", "note"]),
                  let seen = expected["seen"] as? String, line.seen.contains(seen) else { return false }
            let isTheMeasureAsStated = (expected["measure"] as? String).map { line.measure == $0 } ?? true
            let isTheNoteAsStated = (expected["note"] as? String).map { line.note?.contains($0) ?? false } ?? true
            return isTheMeasureAsStated && isTheNoteAsStated
        }
    }

    func testEveryScenarioEndsOnItsExpectedEvidence() throws {
        for scenario in try scenarios() {
            let lastSecond = try play(scenario).lastSecond
            XCTAssertEqual(lastSecond.originsWanted, [], "\(scenario.name): questions about origins were left unanswered")
            if let notCovered = scenario.expectedNotCovered {
                XCTAssertEqual(lastSecond.notCovered.map(\.what), notCovered, "\(scenario.name)")
            }
            for expected in scenario.expectedApps {
                let app = try XCTUnwrap(expected["app"] as? String)
                XCTAssertEqual(Set(expected.keys).subtracting(Self.whatAScenarioMayExpectOfAnApp), [],
                               "\(scenario.name): an expectation this checker does not know")
                let found = lastSecond.apps.first { $0.name == app }
                if expected["isAbsent"] as? Bool == true {
                    XCTAssertNil(found, "\(scenario.name): \(app) should be absent")
                    continue
                }
                let evidence = try XCTUnwrap(found, "\(scenario.name): \(app) is missing from the evidence")
                if let finding = expected["finding"] as? String {
                    XCTAssertEqual(evidence.finding?.level.rawValue ?? "none", finding, "\(scenario.name): \(app)")
                }
                if let usage = expected["usage"] as? String {
                    XCTAssertEqual(evidence.usage.rawValue, usage, "\(scenario.name): \(app)")
                }
                for wanted in expected["evidenceContains"] as? [[String: Any]] ?? [] {
                    XCTAssertEqual(Set(wanted.keys).subtracting(["seen", "measure", "services"]), [],
                                   "\(scenario.name): \(app) is expected to have evidence this checker does not know")
                    XCTAssertTrue(evidence.finding?.evidence.contains { matches($0, expected: wanted) } ?? false,
                                  "\(scenario.name): \(app) has no AI evidence matching \(wanted)")
                }
                for needle in expected["flagsContain"] as? [String] ?? [] {
                    XCTAssertTrue(evidence.flags.contains { $0.contains(needle) },
                                  "\(scenario.name): \(app) has no flag containing \"\(needle)\"")
                }
            }
        }
    }

    func testEveryScenarioConcludesWithItsExpectedReport() throws {
        var scenariosThatExpectSomethingOfTheReport = 0
        for scenario in try scenarios() {
            let report = try play(scenario).concluded
            let expected = scenario.expectedOfTheReport
            scenariosThatExpectSomethingOfTheReport += expected.isEmpty ? 0 : 1
            XCTAssertEqual(Set(expected.keys).subtracting(Self.whatAScenarioMayExpectOfTheReport), [],
                           "\(scenario.name): an expectation this checker does not know")

            if let hasInvitation = expected["hasInvitation"] as? Bool {
                XCTAssertEqual(report.invitation != nil, hasInvitation, "\(scenario.name)")
            }
            if let isRehearsal = expected["isRehearsal"] as? Bool {
                XCTAssertEqual(report.session.isRehearsal, isRehearsal, "\(scenario.name)")
            }
            if let endedBy = expected["endedBy"] as? String {
                XCTAssertEqual(report.session.endedBy.rawValue, endedBy, "\(scenario.name)")
            }
            if let secondsCovered = expected["secondsCovered"] as? Int {
                XCTAssertEqual(report.session.secondsCovered, secondsCovered, "\(scenario.name)")
            }
            if let notCovered = expected["notCovered"] as? [String] {
                XCTAssertEqual(report.notCovered.map(\.what), notCovered, "\(scenario.name)")
            }
            if let leftOut = expected["partsOfTheOperatingSystemLeftOut"] as? Int {
                XCTAssertEqual(report.partsOfTheOperatingSystemLeftOut, leftOut, "\(scenario.name)")
            }
            if let timeline = expected["timeline"] as? [[String: Any]] {
                let stretches = timeline.map {
                    FocusStretch(app: $0["app"] as? String ?? "", fromSecond: $0["fromSecond"] as? Int ?? -1,
                                 toSecond: $0["toSecond"] as? Int ?? -1)
                }
                XCTAssertEqual(report.timeline, stretches, "\(scenario.name)")
            }
            if let expectedDevices = expected["cameraAndMicrophone"] as? [String: Any] {
                XCTAssertEqual(Set(expectedDevices.keys), ["cameras", "soundInputs", "programsByName", "finding"],
                               "\(scenario.name): the cameras, the sound inputs, the programs by name and the finding are all stated")
                let stated = try XCTUnwrap(report.cameraAndMicrophone, "\(scenario.name): the report has no camera and microphone part")
                let expectedFinding = expectedDevices["finding"] as? [String: Any]
                XCTAssertEqual(stated.finding?.level.rawValue, expectedFinding?["level"] as? String, "\(scenario.name): the level")
                XCTAssertEqual(stated.finding?.softwareDevices.rawValue, expectedFinding?["softwareDevices"] as? String,
                               "\(scenario.name): the software devices")
                XCTAssertEqual(Set(expectedFinding?.keys.map { $0 } ?? []).subtracting(["level", "softwareDevices"]), [],
                               "\(scenario.name): an expectation this checker does not know")
                XCTAssertTrue(areMet(expectedDevices["cameras"] as? [[String: Any]] ?? [], by: stated.cameras),
                              "\(scenario.name): the camera lines are \(stated.cameras)")
                for (field, linesByApp) in [("soundInputs", stated.soundInputs), ("programsByName", stated.programsByName)] {
                    let expectedByApp = expectedDevices[field] as? [[String: Any]] ?? []
                    XCTAssertEqual(linesByApp.map(\.app), expectedByApp.map { $0["app"] as? String ?? "" }, "\(scenario.name): \(field)")
                    for (expectedOfAnApp, ofAnApp) in zip(expectedByApp, linesByApp) {
                        XCTAssertEqual(Set(expectedOfAnApp.keys), ["app", "lines"], "\(scenario.name): an expectation this checker does not know")
                        XCTAssertTrue(areMet(expectedOfAnApp["lines"] as? [[String: Any]] ?? [], by: ofAnApp.lines),
                                      "\(scenario.name): the lines of \(ofAnApp.app) in \(field) are \(ofAnApp.lines)")
                    }
                }
            }
            for expectedApp in expected["apps"] as? [[String: Any]] ?? [] {
                let name = try XCTUnwrap(expectedApp["app"] as? String)
                XCTAssertEqual(Set(expectedApp.keys).subtracting(Self.whatAScenarioMayExpectOfAnAppInTheReport), [],
                               "\(scenario.name): an expectation this checker does not know")
                let listed = report.apps.first { $0.name == name }
                if expectedApp["isAbsent"] as? Bool == true {
                    XCTAssertNil(listed, "\(scenario.name): \(name) should be absent from the report")
                    continue
                }
                let app = try XCTUnwrap(listed, "\(scenario.name): \(name) is missing from the report")
                if let hasFinding = expectedApp["hasFinding"] as? Bool {
                    XCTAssertEqual(app.finding != nil, hasFinding, "\(scenario.name): \(name)")
                }
                if let isWithinPolicy = expectedApp["isWithinPolicy"] as? Bool {
                    XCTAssertEqual(app.finding?.isWithinPolicy, isWithinPolicy, "\(scenario.name): \(name)")
                }
                if let microphoneSeconds = expectedApp["microphoneSeconds"] as? Int {
                    XCTAssertEqual(app.microphoneSeconds, microphoneSeconds, "\(scenario.name): \(name)")
                }
                if let hasIcon = expectedApp["hasIcon"] as? Bool {
                    XCTAssertEqual(app.icon != nil, hasIcon, "\(scenario.name): \(name)")
                }
            }
        }
        XCTAssertGreaterThanOrEqual(scenariosThatExpectSomethingOfTheReport, 7)
    }

    private static let whatAScenarioMayExpectOfAnApp: Set<String> =
        ["app", "isAbsent", "finding", "usage", "evidenceContains", "flagsContain"]
    private static let whatAScenarioMayExpectOfTheReport: Set<String> =
        ["hasInvitation", "isRehearsal", "endedBy", "secondsCovered", "notCovered", "apps", "partsOfTheOperatingSystemLeftOut",
         "timeline", "cameraAndMicrophone"]
    private static let whatAScenarioMayExpectOfAnAppInTheReport: Set<String> =
        ["app", "isAbsent", "hasFinding", "isWithinPolicy", "microphoneSeconds", "hasIcon"]
}
