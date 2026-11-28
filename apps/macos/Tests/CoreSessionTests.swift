// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

/// The Swift bridge itself: that every field the app sends is one the core knows, that every
/// field has an effect, and that failures come back as errors.
///
/// The core refuses any field it does not know. So a test that sends a field with a value,
/// and gets a report back, proves that Swift and Rust agree on that field's name.
final class CoreSessionTests: XCTestCase {
    /// A snapshot with every field set, so a field the core does not know cannot hide.
    private func fullSnapshot() -> SecondSnapshot {
        var snapshot = SecondSnapshot()
        snapshot.cpuByApp = ["Helper": 40, "Editor": 5]
        snapshot.windows = [
            WindowFact(app: "Helper", width: 480, height: 320, alpha: 0.9, isNormalLevel: false, isHiddenFromCapture: true),
            WindowFact(app: "Editor", width: 1200, height: 800),
        ]
        snapshot.offScreenHiddenApps = ["Helper"]
        snapshot.focusedApp = "Editor"
        snapshot.input = InputCounts(keys: 7, clicks: 2, scrolls: 1)
        snapshot.playingApps = ["Player"]
        snapshot.recordingApps = ["Helper"]
        snapshot.connections = ["Helper": ConnectionBurst(count: 2, hosts: ["api.openai.com", "203.0.113.9"])]
        snapshot.bundledApps = ["Editor"]
        snapshot.isNetworkVisible = false
        return snapshot
    }

    private func fullContext() -> SessionContext {
        SessionContext(canReadKeyboardFocus: false, displayCount: 2, isMirrored: true, isVirtualMachine: true)
    }

    /// An origin with every field set to something other than its default.
    private func fullOrigin(_ signature: Signature = .selfSigned) -> Provenance {
        Provenance(location: "~/Downloads/Helper.app", signature: signature, isInUnusualPlace: true, launcher: "Launcher",
                   hasNameTwin: true)
    }

    /// Plays the same second several times, answering the core's questions, and returns the last report.
    private func observe(seconds: Int, origin: Provenance, in session: CoreSession = CoreSession()) throws -> Report {
        var report = Report(apps: [], notes: [], wantsOrigin: [])
        for _ in 0..<seconds {
            report = try session.observe(fullSnapshot(), context: fullContext())
            if !report.wantsOrigin.isEmpty {
                report = try session.learn(Dictionary(uniqueKeysWithValues: report.wantsOrigin.map { ($0, origin) }))
            }
        }
        return report
    }

    func testEveryFieldTheAppSendsIsUnderstoodAndHasAnEffect() throws {
        let report = try observe(seconds: 12, origin: fullOrigin())
        XCTAssertEqual(report.wantsOrigin, [])
        XCTAssertEqual(report.notes.count, 5, "the network, keyboard focus, displays, mirroring and the virtual machine")

        let apps = Dictionary(uniqueKeysWithValues: report.apps.map { ($0.name, $0) })
        let editor = try XCTUnwrap(apps["Editor"])
        XCTAssertEqual(editor.assessment, .activeUse)
        XCTAssertEqual(editor.assessmentLabel, "In active use")
        XCTAssertTrue(editor.isBundledApp)
        XCTAssertTrue(editor.isUserFacing)
        XCTAssertNil(editor.ai)
        XCTAssertEqual(editor.leaves.map(\.name), ["Display", "Focus and input", "Processor", "Network", "Audio", "Microphone"])
        XCTAssertTrue(editor.leaves[1].detail.contains("84 keys, 24 clicks, 12 scrolls"), editor.leaves[1].detail)
        XCTAssertTrue(editor.leaves[3].detail.hasPrefix("Unknown"), "the network is not in view")
        XCTAssertEqual(editor.totals.map(\.seconds), [12])
        XCTAssertEqual(editor.totals.map(\.label), ["In active use"])
        XCTAssertEqual(apps["Player"]?.assessment, .passiveUse)

        let helper = try XCTUnwrap(apps["Helper"])
        XCTAssertFalse(helper.isBundledApp)
        let finding = try XCTUnwrap(helper.ai)
        XCTAssertEqual(finding.level, .hiddenAssistant)
        XCTAssertEqual(finding.label, "Likely hidden AI assistant")
        for expected in ["OpenAI", "cannot see for 12s", "not on screen", "microphone", "Was started by Launcher",
                         "Signed without a developer identity", "~/Downloads/Helper.app", "same name"] {
            XCTAssertTrue(finding.evidence.contains { $0.contains(expected) },
                          "no evidence mentions \"\(expected)\": \(finding.evidence)")
        }
        XCTAssertTrue(helper.flags.contains { $0.contains("hidden from screen capture") })
    }

    func testEveryKindOfSignatureIsUnderstood() throws {
        let line = { (signature: Signature) -> [String] in
            let report = try self.observe(seconds: 12, origin: self.fullOrigin(signature))
            let evidence = try XCTUnwrap(report.apps.first { $0.name == "Helper" }?.ai?.evidence)
            return evidence.filter { $0.localizedCaseInsensitiveContains("signed") }
        }
        XCTAssertEqual(try line(.unsigned), ["Not signed by any developer."])
        XCTAssertEqual(try line(.selfSigned).count, 1)
        XCTAssertEqual(try line(.developer), [])
        XCTAssertEqual(try line(.unknown), [], "an origin that could not be read is not held against the app")
    }

    func testAnOriginWithNothingKnownIsAccepted() throws {
        let report = try observe(seconds: 12, origin: Provenance())
        XCTAssertEqual(report.apps.first { $0.name == "Helper" }?.ai?.level, .hiddenAssistant)
    }

    func testResetStartsANewSession() throws {
        let session = CoreSession()
        _ = try observe(seconds: 12, origin: fullOrigin(), in: session)
        session.reset()
        let report = try session.observe(SecondSnapshot(), context: SessionContext())
        XCTAssertEqual(report.apps.count, 0)
        XCTAssertEqual(report.notes, [])
    }

    func testARequestTheCoreCannotReadComesBackAsAnError() {
        let session = CoreSession()
        XCTAssertThrowsError(try session.send(.observe, json: Data("{\"snapshot\": {\"focussedApp\": \"x\"}}".utf8))) { error in
            guard case CoreSession.Failure.refused(let reason) = error else { return XCTFail("\(error)") }
            XCTAssertTrue(reason.contains("focussedApp"), reason)
        }
        XCTAssertThrowsError(try session.send(.learn, json: Data("{\"origins\": {\"x\": {\"launchedBy\": \"y\"}}}".utf8)))
        XCTAssertThrowsError(try session.send(.learn, json: Data("not json".utf8)))
        XCTAssertThrowsError(try session.send(.observe, json: Data()))
    }

    func testCountsAsLargeAsTheAppCanSendAreAccepted() throws {
        var snapshot = SecondSnapshot()
        snapshot.focusedApp = "Editor"
        snapshot.input = InputCounts(keys: .max, clicks: .max, scrolls: .max)
        snapshot.connections = ["Editor": ConnectionBurst(count: .max, hosts: [])]
        let session = CoreSession()
        for _ in 0..<3 {
            let report = try session.observe(snapshot, context: SessionContext(displayCount: .max))
            XCTAssertEqual(report.apps.first?.assessment, .activeUse)
        }
    }

    func testATotalThatWentBackwardsCountsAsNothingNew() {
        let earlier = InputCounters(keys: 100, clicks: 5, scrolls: 7)
        let delta = InputCounters(keys: 103, clicks: 9, scrolls: 2).since(earlier)
        XCTAssertEqual([delta.keys, delta.clicks, delta.scrolls], [3, 4, 0])
    }

    func testLevelsRankFromMostToLeastSerious() {
        XCTAssertEqual(AIFinding.Level.allCases.map(\.rank), [0, 1, 2])
        XCTAssertLessThan(AIFinding.Level.hiddenAssistant.rank, AIFinding.Level.aiUse.rank)
    }

    func testTheCoreReportsItsVersion() {
        XCTAssertFalse(CoreSession.coreVersion.isEmpty)
    }
}
