// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class ScenarioTests: XCTestCase {
    private struct Scenario {
        let name: String
        let oneRequestPerSecond: [Data]
        let origins: [String: Any]
        let expectedApps: [[String: Any]]
        let expectedNotes: Int?

        init(file: URL) throws {
            let json = try XCTUnwrap(JSONSerialization.jsonObject(with: Data(contentsOf: file)) as? [String: Any])
            name = try XCTUnwrap(json["name"] as? String)
            origins = json["origins"] as? [String: Any] ?? [:]
            let expect = try XCTUnwrap(json["expect"] as? [String: Any])
            expectedApps = expect["apps"] as? [[String: Any]] ?? []
            expectedNotes = expect["notes"] as? Int

            let steps = try XCTUnwrap(json["steps"] as? [[String: Any]])
            let loops = json["loops"] as? Int ?? 1
            var requests: [Data] = []
            for _ in 0..<loops {
                for step in steps {
                    let snapshot = step["snapshot"] as? [String: Any] ?? [:]
                    let context = step["context"] as? [String: Any] ?? [:]
                    let request = try JSONSerialization.data(withJSONObject: ["snapshot": snapshot, "context": context])
                    requests += Array(repeating: request, count: step["repeat"] as? Int ?? 1)
                }
            }
            oneRequestPerSecond = requests
        }
    }

    private static let originWhenTheScenarioGivesNone: [String: Any] = ["signature": "developer"]

    private static let repositoryRoot = URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
    private static let scenarioFolder = repositoryRoot.appendingPathComponent("core/fixtures/scenarios")

    private func scenarios() throws -> [Scenario] {
        let files = try FileManager.default.contentsOfDirectory(at: Self.scenarioFolder, includingPropertiesForKeys: nil)
            .filter { $0.pathExtension == "json" }
            .sorted { $0.lastPathComponent < $1.lastPathComponent }
        XCTAssertGreaterThanOrEqual(files.count, 10, "the scenarios are missing from \(Self.scenarioFolder.path)")
        return try files.map(Scenario.init(file:))
    }

    private func play(_ scenario: Scenario) throws -> Report {
        let session = CoreSession()
        var report = Report(apps: [], notes: [], wantsOrigin: [])
        for request in scenario.oneRequestPerSecond {
            report = try session.send(.observe, json: request)
            if !report.wantsOrigin.isEmpty {
                let answers = report.wantsOrigin.map { ($0, scenario.origins[$0] ?? Self.originWhenTheScenarioGivesNone) }
                let origins = Dictionary(answers, uniquingKeysWith: { first, _ in first })
                report = try session.send(.learn, json: JSONSerialization.data(withJSONObject: ["origins": origins]))
            }
        }
        return report
    }

    func testEveryScenarioEndsOnItsExpectedVerdict() throws {
        for scenario in try scenarios() {
            let report = try play(scenario)
            XCTAssertEqual(report.wantsOrigin, [], "\(scenario.name): questions about origins were left unanswered")
            if let notes = scenario.expectedNotes {
                XCTAssertEqual(report.notes.count, notes, "\(scenario.name): notes were \(report.notes)")
            }
            for expected in scenario.expectedApps {
                let app = try XCTUnwrap(expected["app"] as? String)
                let found = report.apps.first { $0.name == app }
                if expected["absent"] as? Bool == true {
                    XCTAssertNil(found, "\(scenario.name): \(app) should be absent")
                    continue
                }
                let evidence = try XCTUnwrap(found, "\(scenario.name): \(app) is missing from the report")
                if let ai = expected["ai"] as? String {
                    XCTAssertEqual(evidence.ai?.level.rawValue ?? "none", ai, "\(scenario.name): \(app)")
                }
                if let assessment = expected["assessment"] as? String {
                    XCTAssertEqual(evidence.assessment.rawValue, assessment, "\(scenario.name): \(app)")
                }
                for needle in expected["evidenceContains"] as? [String] ?? [] {
                    XCTAssertTrue(evidence.ai?.evidence.contains { $0.contains(needle) } ?? false,
                                  "\(scenario.name): \(app) has no AI evidence containing \"\(needle)\"")
                }
                for needle in expected["flagsContain"] as? [String] ?? [] {
                    XCTAssertTrue(evidence.flags.contains { $0.contains(needle) },
                                  "\(scenario.name): \(app) has no flag containing \"\(needle)\"")
                }
            }
        }
    }
}
