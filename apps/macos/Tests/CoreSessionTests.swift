// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class CoreSessionTests: XCTestCase {
    private func snapshotWithEveryFieldSet() -> SecondSnapshot {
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

    private func contextWithEveryFieldSet() -> SessionContext {
        SessionContext(canReadKeyboardFocus: false, displayCount: 2, isMirrored: true, isVirtualMachine: true)
    }

    private func originWithEveryFieldSet(_ signature: Signature = .selfSigned) -> Provenance {
        Provenance(location: "~/Downloads/Helper.app", signature: signature, isInUnusualPlace: true, launcher: "Launcher",
                   hasNameTwin: true)
    }

    private static let everythingNotCovered =
        ["Network connections", "Keyboard focus", "A second display", "Display mirroring", "A virtual machine"]

    private enum Reading {
        case whileTheSessionRuns, afterTheSessionEnded
    }

    private func assertEveryKindOfEvidenceIsRead(in evidence: [EvidenceLine], _ reading: Reading,
                                                 file: StaticString = #filePath, line: UInt = #line) {
        let isLive = reading == .whileTheSessionRuns
        let expected: [(seen: String, measure: String?)] = [
            ("Contacted listed AI services", "OpenAI"),
            ("Opened connections to listed AI services", isLive ? "12 in the last minute" : "12"),
            ("Had windows that screen capture cannot see", "12s"),
            ("Had windows that screen capture cannot see which were not on screen", "12s"),
            ("Had no window of its own on screen that screen capture can see", nil),
            ("Used the microphone", "12s"),
            ("Was started by Launcher", nil),
            ("Signed without a developer identity, as a program built on this computer would be", nil),
            ("Ran from outside the usual app folders", isLive ? "~/Downloads/Helper.app" : nil),
            ("Another app with the same name ran from a different place", nil),
        ]
        for wanted in expected {
            XCTAssertTrue(evidence.contains(EvidenceLine(seen: wanted.seen, measure: wanted.measure)),
                          "no evidence reads \(wanted): \(evidence)", file: file, line: line)
        }
        XCTAssertEqual(evidence.count, expected.count, "\(evidence)", file: file, line: line)
    }

    private func invitation(policy: Policy = .notAllowed, level: ObservationLevel = .standard) -> Invitation {
        Invitation(version: 1, id: "q3J8m0Yw2bq1sVfXkT9cUA", company: "Northwind", interviewer: "Dana Okafor",
                   title: "Senior engineer interview", startsAt: "2026-12-04T10:00:00Z", minutes: 45, policy: policy, level: level)
    }

    private func snapshotOfAChatSiteInTheOpen() -> SecondSnapshot {
        var snapshot = SecondSnapshot()
        snapshot.windows = [WindowFact(app: "Browser", width: 1200, height: 800)]
        snapshot.focusedApp = "Browser"
        snapshot.input = InputCounts(keys: 4)
        snapshot.connections = ["Browser": ConnectionBurst(count: 1, hosts: ["chatgpt.com"])]
        return snapshot
    }

    private func reportOfAChatSiteInTheOpen(under invitation: Invitation?, isRehearsal: Bool = false,
                                            endedBy: EndedBy = .schedule) throws -> CoreSession.ConcludedSession {
        let session = CoreSession()
        try session.begin(invitation: invitation, startedAt: Date(timeIntervalSince1970: 0), isRehearsal: isRehearsal)
        for _ in 0..<20 {
            let report = try session.observe(snapshotOfAChatSiteInTheOpen(), context: SessionContext())
            if !report.wantsOrigin.isEmpty {
                _ = try session.learn(Dictionary(uniqueKeysWithValues: report.wantsOrigin.map { ($0, Provenance(signature: .developer)) }))
            }
        }
        return try session.conclude(endedAt: Date(timeIntervalSince1970: 20), endedBy: endedBy)
    }

    private func link(carrying invitation: Invitation, start: String = "sapiens://invite/") throws -> String {
        let payload = try JSONEncoder().encode(invitation).base64EncodedString()
            .replacingOccurrences(of: "+", with: "-").replacingOccurrences(of: "/", with: "_").replacingOccurrences(of: "=", with: "")
        return start + payload
    }

    private func lastReport(afterSeconds seconds: Int, answeringOriginsWith origin: Provenance,
                            in session: CoreSession = CoreSession()) throws -> Report {
        var report = Report(apps: [], notCovered: [], wantsOrigin: [])
        for _ in 0..<seconds {
            report = try session.observe(snapshotWithEveryFieldSet(), context: contextWithEveryFieldSet())
            if !report.wantsOrigin.isEmpty {
                report = try session.learn(Dictionary(uniqueKeysWithValues: report.wantsOrigin.map { ($0, origin) }))
            }
        }
        return report
    }

    func testEveryFieldTheAppSendsIsUnderstoodAndHasAnEffect() throws {
        let report = try lastReport(afterSeconds: 12, answeringOriginsWith: originWithEveryFieldSet())
        XCTAssertEqual(report.wantsOrigin, [])
        XCTAssertEqual(report.notCovered.map(\.what), Self.everythingNotCovered)
        XCTAssertTrue(report.notCovered.allSatisfy { $0.detail.hasSuffix(".") }, "\(report.notCovered)")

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
        assertEveryKindOfEvidenceIsRead(in: finding.evidence, .whileTheSessionRuns)
        XCTAssertTrue(helper.flags.contains { $0.contains("hidden from screen capture") })
    }

    func testEveryFieldOfASessionAndItsReportIsSentAndRead() throws {
        let session = CoreSession()
        let sent = invitation(policy: .allowedIfDisclosed, level: .full)
        let began = try session.begin(invitation: sent, startedAt: Date(timeIntervalSince1970: 0), isRehearsal: false)
        XCTAssertEqual(began, SessionOpening(invitation: sent, startedAt: "1970-01-01T00:00:00Z", isRehearsal: false))

        _ = try lastReport(afterSeconds: 12, answeringOriginsWith: originWithEveryFieldSet(), in: session)
        let concluded = try session.conclude(endedAt: Date(timeIntervalSince1970: 2700), endedBy: .schedule)
        let report = concluded.report

        XCTAssertEqual(report.version, 1)
        XCTAssertEqual(report.invitation, sent)
        XCTAssertEqual(report.session.startedAt, "1970-01-01T00:00:00Z")
        XCTAssertEqual(report.session.endedAt, "1970-01-01T00:45:00Z")
        XCTAssertEqual(report.session.endedBy, .schedule)
        XCTAssertFalse(report.session.isRehearsal)
        XCTAssertEqual(report.session.secondsCovered, 12)
        XCTAssertEqual(report.notCovered.map(\.what), Self.everythingNotCovered)
        XCTAssertEqual(report.notCovered[2].detail, "Connected throughout. What it showed is not known.")
        XCTAssertEqual(report.timeline, [FocusStretch(app: "Editor", fromSecond: 0, toSecond: 12)])
        XCTAssertEqual(report.apps.first?.name, "Editor", "most actively used first")

        let helper = try XCTUnwrap(report.apps.first { $0.name == "Helper" })
        XCTAssertEqual(helper.id, "Helper")
        XCTAssertEqual(helper.usage, .passiveUse)
        XCTAssertEqual(helper.usageLabel, "In passive use")
        XCTAssertEqual(helper.secondsByUsage.map(\.usage), [.passiveUse])
        XCTAssertEqual(helper.secondsByUsage.map(\.label), ["In passive use"])
        XCTAssertEqual(helper.secondsByUsage.map(\.seconds), [12])
        XCTAssertEqual(helper.microphoneSeconds, 12)
        let finding = try XCTUnwrap(helper.finding)
        XCTAssertEqual(finding.level, .hiddenAssistant)
        XCTAssertEqual(finding.label, "Likely hidden AI assistant")
        XCTAssertFalse(finding.isWithinPolicy)
        assertEveryKindOfEvidenceIsRead(in: finding.evidence, .afterTheSessionEnded)

        let editor = try XCTUnwrap(report.apps.first { $0.name == "Editor" })
        XCTAssertNil(editor.finding)
        XCTAssertEqual(editor.microphoneSeconds, 0)
    }

    func testTheReportIsKeptAsTheCoreWroteItWithNothingAddedOrRemoved() throws {
        let concluded = try reportOfAChatSiteInTheOpen(under: nil, isRehearsal: true)
        let written = try XCTUnwrap(JSONSerialization.jsonObject(with: concluded.reportAsJSON) as? [String: Any])
        XCTAssertEqual(Set(written.keys), ["version", "invitation", "session", "notCovered", "apps", "timeline"])
        XCTAssertTrue(written["invitation"] is NSNull, "no invitation is written as null, not left out")
        XCTAssertEqual(written["version"] as? Int, 1)
        let browser = try XCTUnwrap((written["apps"] as? [[String: Any]])?.first)
        XCTAssertEqual(Set(browser.keys), ["name", "usage", "usageLabel", "secondsByUsage", "microphoneSeconds", "finding"])
        let evidence = try XCTUnwrap((browser["finding"] as? [String: Any])?["evidence"] as? [[String: Any]])
        XCTAssertEqual(evidence.first?["seen"] as? String, "Contacted listed AI services")
        XCTAssertEqual(evidence.first?["measure"] as? String, "OpenAI")
        XCTAssertEqual(try JSONDecoder().decode(SessionReport.self, from: concluded.reportAsJSON).apps.map(\.name), ["Browser"])
    }

    func testEveryPolicyAndLevelIsUnderstoodAndThePolicyDecidesWhatIsWithinIt() throws {
        let isWithinPolicy = { (policy: Policy, level: ObservationLevel) -> Bool? in
            let concluded = try self.reportOfAChatSiteInTheOpen(under: self.invitation(policy: policy, level: level))
            XCTAssertEqual(concluded.report.invitation?.policy, policy)
            XCTAssertEqual(concluded.report.invitation?.level, level)
            XCTAssertEqual(concluded.report.apps.first?.finding?.level, .aiUse)
            return concluded.report.apps.first?.finding?.isWithinPolicy
        }
        XCTAssertEqual(try isWithinPolicy(.notAllowed, .standard), false)
        XCTAssertEqual(try isWithinPolicy(.allowedIfDisclosed, .full), true)
        XCTAssertEqual(try isWithinPolicy(.allowed, .standard), true)
    }

    func testARehearsalWithNoInvitationIsReportedAsOne() throws {
        let report = try reportOfAChatSiteInTheOpen(under: nil, isRehearsal: true).report
        XCTAssertTrue(report.session.isRehearsal)
        XCTAssertNil(report.invitation)
        XCTAssertEqual(report.apps.first?.finding?.isWithinPolicy, false)
        XCTAssertEqual(report.notCovered, [])
    }

    func testTheReportSaysWhenTheCandidateEndedTheSession() throws {
        let report = try reportOfAChatSiteInTheOpen(under: invitation(), endedBy: .candidate).report
        XCTAssertEqual(report.session.endedBy, .candidate)
        XCTAssertEqual(report.session.endedAt, "1970-01-01T00:00:20Z")
        XCTAssertEqual(report.session.secondsCovered, 20)
    }

    func testASessionTheFormatDoesNotAllowIsRefused() {
        let session = CoreSession()
        XCTAssertThrowsError(try session.begin(invitation: nil, startedAt: Date(), isRehearsal: false)) { error in
            guard case CoreSession.Failure.refused(let reason) = error else { return XCTFail("\(error)") }
            XCTAssertTrue(reason.contains("needs an invitation"), reason)
        }
        let unknownField = "{\"invitation\": null, \"startedAt\": \"2026-12-04T10:00:00Z\", \"isRehearsal\": true, \"record\": true}"
        XCTAssertThrowsError(try session.begin(json: Data(unknownField.utf8)))
        XCTAssertThrowsError(try session.conclude(endedAt: Date(), endedBy: .schedule), "nothing was begun")
        XCTAssertThrowsError(try session.conclude(json: Data("{\"endedBy\": \"schedule\"}".utf8)))
    }

    func testAnInvitationIsReadFromEitherFormOfItsLink() throws {
        let sent = invitation(policy: .allowed, level: .full)
        XCTAssertEqual(try CoreSession.invitation(fromLink: link(carrying: sent)), sent)
        XCTAssertEqual(try CoreSession.invitation(fromLink: link(carrying: sent, start: "https://sapiens.example/join/#")), sent)
    }

    func testALinkThatDoesNotCarryAValidInvitationIsRefused() throws {
        XCTAssertThrowsError(try CoreSession.invitation(fromLink: "https://example.com/")) { error in
            guard case CoreSession.Failure.refused(let reason) = error else { return XCTFail("\(error)") }
            XCTAssertEqual(reason, "the link is not an invitation link")
        }
        let tooLong = Invitation(version: 1, id: "q3J8m0Yw2bq1sVfXkT9cUA", company: "Northwind", interviewer: "Dana Okafor",
                                 title: "Senior engineer interview", startsAt: "2026-12-04T10:00:00Z", minutes: 481,
                                 policy: .notAllowed, level: .standard)
        XCTAssertThrowsError(try CoreSession.invitation(fromLink: link(carrying: tooLong))) { error in
            XCTAssertTrue(String(describing: error).contains("minutes must be 5 to 480"), "\(error)")
        }
        let versionTwo = Invitation(version: 2, id: "q3J8m0Yw2bq1sVfXkT9cUA", company: "Northwind", interviewer: "Dana Okafor",
                                    title: "Senior engineer interview", startsAt: "2026-12-04T10:00:00Z", minutes: 45,
                                    policy: .notAllowed, level: .standard)
        XCTAssertThrowsError(try CoreSession.invitation(fromLink: link(carrying: versionTwo)))
    }

    func testEveryKindOfSignatureIsUnderstood() throws {
        let line = { (signature: Signature) -> [String] in
            let report = try self.lastReport(afterSeconds: 12, answeringOriginsWith: self.originWithEveryFieldSet(signature))
            let evidence = try XCTUnwrap(report.apps.first { $0.name == "Helper" }?.ai?.evidence)
            return evidence.map(\.seen).filter { $0.localizedCaseInsensitiveContains("signed") }
        }
        XCTAssertEqual(try line(.unsigned), ["Not signed by any developer"])
        XCTAssertEqual(try line(.selfSigned).count, 1)
        XCTAssertEqual(try line(.developer), [])
        XCTAssertEqual(try line(.unknown), [], "an origin that could not be read is not held against the app")
    }

    func testAnOriginWithNothingKnownIsAccepted() throws {
        let report = try lastReport(afterSeconds: 12, answeringOriginsWith: Provenance())
        XCTAssertEqual(report.apps.first { $0.name == "Helper" }?.ai?.level, .hiddenAssistant)
    }

    func testResetStartsANewSession() throws {
        let session = CoreSession()
        _ = try lastReport(afterSeconds: 12, answeringOriginsWith: originWithEveryFieldSet(), in: session)
        session.reset()
        let report = try session.observe(SecondSnapshot(), context: SessionContext())
        XCTAssertEqual(report.apps.count, 0)
        XCTAssertEqual(report.notCovered, [])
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
