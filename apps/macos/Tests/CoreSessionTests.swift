// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class CoreSessionTests: XCTestCase {
    private func snapshotWithEveryFieldSet() -> SecondSnapshot {
        var snapshot = SecondSnapshot.quietWithTheNetworkInView()
        snapshot.cpuByApp = ["Helper": 40, "Editor": 5]
        snapshot.windows = [
            WindowFact(app: "Helper", width: 480, height: 320, alpha: 0.9, isNormalLevel: false, isHiddenFromCapture: true),
            WindowFact(app: "Editor", width: 1200, height: 800),
        ]
        snapshot.appsOfOffScreenWindowsHiddenFromCapture = ["Helper"]
        snapshot.focusedApp = "Editor"
        snapshot.input = InputCounts(keys: 7, clicks: 2, scrolls: 1)
        snapshot.playingApps = ["Player"]
        snapshot.microphoneApps = ["Helper"]
        snapshot.connections = ["Helper": ConnectionBurst(count: 2, destinations: ["api.openai.com", "203.0.113.9"])]
        snapshot.isNetworkVisible = false
        return snapshot
    }

    private func environmentWithEveryFieldSet() -> MachineEnvironment {
        MachineEnvironment(canReadKeyboardFocus: false, canCountInput: true, canReadWhetherWindowsHideFromCapture: true, canReadSoundInputs: true,
                           canReadCameras: true, displayCount: 2, isMirrored: true,
                           isVirtualMachine: true)
    }

    private func originWithEveryFieldSet(_ signature: Signature = .selfSigned) -> Origin {
        Origin(location: "~/Downloads/Helper.app", signature: signature, isInUnusualPlace: true, launcher: "Launcher",
               hasNameTwin: true, icon: Self.iconOfOnePixel)
    }

    private static let iconOfOnePixel =
        "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP4z8DwHwAFAAH/q842iQAAAABJRU5ErkJggg=="

    private static let everythingNotCovered =
        ["Network connections", "Keyboard focus", "A second display", "Display mirroring", "A virtual machine"]

    private enum Reading {
        case whileTheSessionRuns, afterTheSessionEnded
    }

    private func assertEveryKindOfEvidenceIsRead(in evidence: [EvidenceLine], _ reading: Reading,
                                                 file: StaticString = #filePath, line: UInt = #line) {
        let isLive = reading == .whileTheSessionRuns
        let expected: [(seen: String, measure: String?, services: [String])] = [
            ("Contacted listed AI services", nil, ["OpenAI"]),
            ("Opened connections to listed AI services", isLive ? "12 in the last minute" : "12", []),
            ("Had windows that screen capture cannot see", "12s", []),
            ("Had windows that screen capture cannot see which were not on screen", "12s", []),
            ("Had no window of its own on screen that screen capture can see", nil, []),
            ("Used the microphone", "12s", []),
            ("Was started by Launcher", nil, []),
            ("Signed without a developer identity, as a program built on this computer would be", nil, []),
            ("Ran from outside the usual app folders", isLive ? "~/Downloads/Helper.app" : nil, []),
            ("Another app with the same name ran from a different place", nil, []),
        ]
        for wanted in expected {
            XCTAssertTrue(evidence.contains(EvidenceLine(seen: wanted.seen, measure: wanted.measure, services: wanted.services)),
                          "no evidence reads \(wanted): \(evidence)", file: file, line: line)
        }
        XCTAssertEqual(evidence.count, expected.count, "\(evidence)", file: file, line: line)
    }

    private func snapshotOfAChatSiteInTheOpen() -> SecondSnapshot {
        var snapshot = SecondSnapshot.quietWithTheNetworkInView()
        snapshot.windows = [WindowFact(app: "Browser", width: 1200, height: 800)]
        snapshot.focusedApp = "Browser"
        snapshot.input = InputCounts(keys: 4)
        snapshot.connections = ["Browser": ConnectionBurst(count: 1, destinations: ["chatgpt.com"])]
        return snapshot
    }

    private func reportOfAChatSiteInTheOpen(under invitation: Invitation?, isRehearsal: Bool = false,
                                            endedBy: EndedBy = .schedule) throws -> CoreSession.ConcludedSession {
        let session = CoreSession(writtenBy: .example)
        try session.begin(invitation: invitation, startedAt: Date(timeIntervalSince1970: 0), isRehearsal: isRehearsal)
        for _ in 0..<20 {
            let evidence = try session.observe(snapshotOfAChatSiteInTheOpen(), environment: .withNothingOutOfView())
            if !evidence.originsWanted.isEmpty {
                _ = try session.learn(Dictionary(uniqueKeysWithValues: evidence.originsWanted.map { ($0, Origin(signature: .developer)) }))
            }
        }
        return try session.conclude(endedAt: Date(timeIntervalSince1970: 20), endedBy: endedBy)
    }

    private func evidenceOfTheLastSecond(afterSeconds seconds: Int, answeringOriginsWith origin: Origin,
                                         in session: CoreSession = CoreSession(writtenBy: .example)) throws -> EvidenceThisSecond {
        var evidence = EvidenceThisSecond(apps: [], notCovered: [], originsWanted: [])
        for _ in 0..<seconds {
            evidence = try session.observe(snapshotWithEveryFieldSet(), environment: environmentWithEveryFieldSet())
            if !evidence.originsWanted.isEmpty {
                evidence = try session.learn(Dictionary(uniqueKeysWithValues: evidence.originsWanted.map { ($0, origin) }))
            }
        }
        return evidence
    }

    func testEveryFieldTheAppSendsIsUnderstoodAndHasAnEffect() throws {
        let report = try evidenceOfTheLastSecond(afterSeconds: 12, answeringOriginsWith: originWithEveryFieldSet())
        XCTAssertEqual(report.originsWanted, [])
        XCTAssertEqual(report.notCovered.map(\.what), Self.everythingNotCovered)
        XCTAssertTrue(report.notCovered.allSatisfy { $0.detail.hasSuffix(".") }, "\(report.notCovered)")

        let apps = Dictionary(uniqueKeysWithValues: report.apps.map { ($0.name, $0) })
        let editor = try XCTUnwrap(apps["Editor"])
        XCTAssertEqual(editor.usage, .activeUse)
        XCTAssertEqual(editor.usageLabel, "In active use")
        XCTAssertTrue(editor.isUserFacing)
        XCTAssertNil(editor.finding)
        XCTAssertEqual(editor.surfaces.map(\.name), ["Display", "Focus and input", "Processor", "Network", "Audio", "Microphone"])
        XCTAssertEqual(editor.surfaces.map(\.isActive), [true, true, true, false, false, false])
        XCTAssertTrue(editor.surfaces[1].detail.contains("84 keys, 24 clicks, 12 scrolls"), editor.surfaces[1].detail)
        XCTAssertTrue(editor.surfaces[3].detail.hasPrefix("Unknown"), "the network is not in view")
        XCTAssertEqual(editor.secondsByUsage.map(\.usage), [.activeUse])
        XCTAssertEqual(editor.secondsByUsage.map(\.seconds), [12])
        XCTAssertEqual(editor.secondsByUsage.map(\.label), ["In active use"])
        XCTAssertEqual(apps["Player"]?.usage, .passiveUse)

        let helper = try XCTUnwrap(apps["Helper"])
        let finding = try XCTUnwrap(helper.finding)
        XCTAssertEqual(finding.level, .hiddenAssistant)
        XCTAssertEqual(finding.label, "Likely hidden AI assistant")
        assertEveryKindOfEvidenceIsRead(in: finding.evidence, .whileTheSessionRuns)
        XCTAssertTrue(helper.flags.contains { $0.contains("hidden from screen capture") })
    }

    func testWindowsSaidToHideAreNotEvidenceWhenWhetherTheyHideCannotBeRead() throws {
        let session = CoreSession(writtenBy: .example)
        var environment = MachineEnvironment.withNothingOutOfView()
        environment.canReadWhetherWindowsHideFromCapture = false
        var evidence = EvidenceThisSecond(apps: [], notCovered: [], originsWanted: [])
        for _ in 0..<12 {
            evidence = try session.observe(snapshotWithEveryFieldSet(), environment: environment)
            if !evidence.originsWanted.isEmpty {
                let origins = evidence.originsWanted.map { ($0, originWithEveryFieldSet()) }
                evidence = try session.learn(Dictionary(uniqueKeysWithValues: origins))
            }
        }
        XCTAssertEqual(evidence.notCovered.map(\.what), ["Network connections", "Windows hidden from screen sharing"])
        let helper = try XCTUnwrap(evidence.apps.first { $0.name == "Helper" })
        XCTAssertEqual(helper.finding?.level, .aiUse)
        XCTAssertFalse(helper.flags.contains { $0.contains("hidden from screen capture") }, "\(helper.flags)")
    }

    func testEveryFieldOfASessionAndItsReportIsSentAndRead() throws {
        let session = CoreSession(writtenBy: .example)
        let sent = Invitation.example(policy: .allowedIfDisclosed, level: .full)
        let began = try session.begin(invitation: sent, startedAt: Date(timeIntervalSince1970: 0), isRehearsal: false)
        XCTAssertEqual(began.opening, SessionOpening(invitation: sent, startedAt: "1970-01-01T00:00:00Z", isRehearsal: false))

        _ = try evidenceOfTheLastSecond(afterSeconds: 12, answeringOriginsWith: originWithEveryFieldSet(), in: session)
        let concluded = try session.conclude(endedAt: Date(timeIntervalSince1970: 2700), endedBy: .schedule)
        let report = try concluded.reportInFull()

        XCTAssertEqual(report.version, 3)
        XCTAssertEqual(report.invitation, sent)
        XCTAssertEqual(report.session.startedAt, "1970-01-01T00:00:00Z")
        XCTAssertEqual(report.session.endedAt, "1970-01-01T00:45:00Z")
        XCTAssertEqual(report.session.endedBy, .schedule)
        XCTAssertFalse(report.session.isRehearsal)
        XCTAssertEqual(report.session.secondsCovered, 12)
        XCTAssertEqual(report.writtenBy, .example)
        XCTAssertEqual(report.notCovered.map(\.what), Self.everythingNotCovered + ["Cameras", "A microphone of an app"],
                       "no camera was listed in any second, and no sound input for the app that listened")
        XCTAssertEqual(report.notCovered[2].detail, "Connected throughout. What it showed is not known.")
        XCTAssertEqual(report.timeline, [FocusStretch(app: "Editor", fromSecond: 0, toSecond: 12)])
        XCTAssertEqual(report.apps.first?.name, "Editor", "most actively used first")

        let helper = try XCTUnwrap(report.apps.first { $0.name == "Helper" })
        XCTAssertEqual(helper.name, "Helper")
        XCTAssertEqual(helper.icon, Self.iconOfOnePixel, "an app with a finding carries its icon")
        XCTAssertEqual(helper.usageAtTheEnd, .passiveUse)
        XCTAssertEqual(helper.usageAtTheEndLabel, "In passive use")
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
        XCTAssertNil(editor.icon, "an app with no finding carries no icon, though the host knew it")
        XCTAssertEqual(editor.microphoneSeconds, 0)
    }

    func testTheReportIsKeptAsTheCoreWroteItWithNothingAddedOrRemoved() throws {
        let concluded = try reportOfAChatSiteInTheOpen(under: nil, isRehearsal: true)
        let written = try XCTUnwrap(JSONSerialization.jsonObject(with: concluded.reportAsTheCoreWroteIt) as? [String: Any])
        XCTAssertEqual(Set(written.keys),
                       ["version", "invitation", "session", "writtenBy", "notCovered", "apps", "cameraAndMicrophone",
                        "partsOfTheOperatingSystemLeftOut", "timeline"])
        XCTAssertTrue(written["invitation"] is NSNull, "no invitation is written as null, not left out")
        XCTAssertEqual(written["version"] as? Int, 3)
        let devices = try XCTUnwrap(written["cameraAndMicrophone"] as? [String: Any])
        XCTAssertEqual(Set(devices.keys), ["cameras", "soundInputs", "programsByName", "finding"])
        XCTAssertTrue(devices["finding"] is NSNull, "a rehearsal carries no level of the camera and microphone, and writes that as null")
        let browser = try XCTUnwrap((written["apps"] as? [[String: Any]])?.first)
        XCTAssertEqual(Set(browser.keys),
                       ["name", "icon", "usageAtTheEnd", "usageAtTheEndLabel", "secondsByUsage", "microphoneSeconds", "finding"])
        XCTAssertTrue(browser["icon"] is NSNull, "an icon the host did not know is written as null, not left out")
        XCTAssertTrue(browser["finding"] is NSNull, "a rehearsal carries no finding, and writes that as null")
        let ofASession = try reportOfAChatSiteInTheOpen(under: .example())
        let inASession = try XCTUnwrap(JSONSerialization.jsonObject(with: ofASession.reportAsTheCoreWroteIt) as? [String: Any])
        let found = try XCTUnwrap((inASession["apps"] as? [[String: Any]])?.first)
        let evidence = try XCTUnwrap((found["finding"] as? [String: Any])?["evidence"] as? [[String: Any]])
        XCTAssertEqual(evidence.first?["seen"] as? String, "Contacted listed AI services")
        XCTAssertTrue(evidence.first?["measure"] is NSNull, "a line that names services has no measure of its own")
        XCTAssertEqual(evidence.first?["services"] as? [String], ["OpenAI"])
        XCTAssertEqual(try JSONDecoder().decode(SessionReport.self, from: concluded.reportAsTheCoreWroteIt).apps.map(\.name), ["Browser"])
    }

    func testTheReportHeldIsByteForByteWhatTheCoreAnsweredWhenAskedToConclude() throws {
        let begin = Data(#"{"invitation": null, "startedAt": "2026-12-04T10:00:00Z", "isRehearsal": true}"#.utf8)
        let observe = Data(#"""
            {"snapshot": {"windows": [{"app": "Browser", "width": 1200, "height": 800}], "focusedApp": "Browser",
                          "connections": {"Browser": {"count": 1, "destinations": ["chatgpt.com"]}}, "isNetworkVisible": true},
             "environment": {"canReadKeyboardFocus": true, "canCountInput": true, "canReadWhetherWindowsHideFromCapture": true, "canReadSoundInputs": true, "canReadCameras": true, "displayCount": 2,
                             "isMirrored": false, "isVirtualMachine": false}}
            """#.utf8)
        let learn = Data(#"{"origins": {"Browser": {"signature": "developer"}}}"#.utf8)
        let conclude = Data(#"{"endedAt": "2026-12-04T10:45:00Z", "endedBy": "candidate", "writtenBy": {"version": "0.1", "build": "1"}}"#.utf8)

        let throughTheBridge = CoreSession(writtenBy: .example)
        try throughTheBridge.begin(json: begin)
        _ = try throughTheBridge.observe(json: observe)
        _ = try throughTheBridge.learn(json: learn)
        let held = try throughTheBridge.conclude(json: conclude).reportAsTheCoreWroteIt

        let straightFromTheCore = sapiens_session_new()
        defer { sapiens_session_free(straightFromTheCore) }
        let answer = { (function: (OpaquePointer?, UnsafePointer<UInt8>?, Int) -> UnsafeMutablePointer<CChar>?, request: Data) -> Data in
            let reply = request.withUnsafeBytes { function(straightFromTheCore, $0.bindMemory(to: UInt8.self).baseAddress, $0.count) }
            defer { sapiens_string_free(reply) }
            return reply.map { Data(bytes: $0, count: strlen($0)) } ?? Data()
        }
        _ = answer(sapiens_session_begin, begin)
        _ = answer(sapiens_session_observe, observe)
        _ = answer(sapiens_session_learn, learn)
        let answered = answer(sapiens_session_conclude, conclude)

        XCTAssertEqual(held, answered)
        let text = try XCTUnwrap(String(data: held, encoding: .utf8))
        XCTAssertTrue(text.hasPrefix(#"{"version":3,"invitation":null,"session":{"startedAt":"2026-12-04T10:00:00Z","#), text)
        XCTAssertTrue(text.contains(#""what":"A second display""#), "the session ran and was reported: \(text)")
    }

    func testARefusalToConcludeIsNeverHeldAsAReport() throws {
        let session = CoreSession(writtenBy: .example)
        XCTAssertThrowsError(try session.conclude(json: Data(#"{"endedAt": "2026-12-04T10:45:00Z", "endedBy": "candidate", "writtenBy": {"version": "0.1", "build": "1"}}"#.utf8))) { error in
            guard case CoreCall.Failure.refused(let reason) = error else { return XCTFail("\(error)") }
            XCTAssertTrue(reason.contains("no session was begun"), reason)
        }
    }

    func testEveryPolicyAndLevelIsUnderstoodAndThePolicyDecidesWhatIsWithinIt() throws {
        let isWithinPolicy = { (policy: Policy, level: ObservationLevel) -> Bool? in
            let concluded = try self.reportOfAChatSiteInTheOpen(under: .example(policy: policy, level: level))
            XCTAssertEqual(concluded.report.invitation?.policy, policy)
            XCTAssertEqual(concluded.report.invitation?.level, level)
            XCTAssertEqual(try concluded.reportInFull().apps.first?.finding?.level, .aiUse)
            return try concluded.reportInFull().apps.first?.finding?.isWithinPolicy
        }
        XCTAssertEqual(try isWithinPolicy(.notAllowed, .standard), false)
        XCTAssertEqual(try isWithinPolicy(.allowedIfDisclosed, .full), true)
        XCTAssertEqual(try isWithinPolicy(.allowed, .standard), true)
    }

    func testARehearsalWithNoInvitationIsReportedAsOne() throws {
        let report = try reportOfAChatSiteInTheOpen(under: nil, isRehearsal: true).report
        XCTAssertTrue(report.session.isRehearsal)
        XCTAssertNil(report.invitation)
        XCTAssertEqual(report.notCovered, [])
    }

    func testTheReportOfARehearsalLeavesOutWhatASessionWouldReportSoRehearsingShowsNoFinding() throws {
        XCTAssertEqual(try reportOfAChatSiteInTheOpen(under: .example()).reportInFull().apps.first?.finding?.level, .aiUse)
        for invitation in [nil, Invitation.example()] {
            let rehearsal = try reportOfAChatSiteInTheOpen(under: invitation, isRehearsal: true)
            XCTAssertEqual(try rehearsal.reportInFull().apps.map(\.name), ["Browser"])
            XCTAssertNil(try rehearsal.reportInFull().apps.first?.finding)
            XCTAssertNil(try rehearsal.reportInFull().apps.first?.icon)
            let written = String(decoding: rehearsal.reportAsTheCoreWroteIt, as: UTF8.self)
            XCTAssertFalse(written.contains("Contacted listed AI services") || written.contains("aiUse"), written)
        }
    }

    func testTheReportSaysWhenTheCandidateEndedTheSession() throws {
        let report = try reportOfAChatSiteInTheOpen(under: .example(), endedBy: .candidate).report
        XCTAssertEqual(report.session.endedBy, .candidate)
        XCTAssertEqual(report.session.endedAt, "1970-01-01T00:00:20Z")
        XCTAssertEqual(report.session.secondsCovered, 20)
    }

    func testASessionTheFormatDoesNotAllowIsRefused() {
        let session = CoreSession(writtenBy: .example)
        XCTAssertThrowsError(try session.begin(invitation: nil, startedAt: Date(), isRehearsal: false)) { error in
            guard case CoreCall.Failure.refused(let reason) = error else { return XCTFail("\(error)") }
            XCTAssertTrue(reason.contains("needs an invitation"), reason)
        }
        let unknownField = "{\"invitation\": null, \"startedAt\": \"2026-12-04T10:00:00Z\", \"isRehearsal\": true, \"record\": true}"
        XCTAssertThrowsError(try session.begin(json: Data(unknownField.utf8)))
        XCTAssertThrowsError(try session.conclude(endedAt: Date(), endedBy: .schedule), "nothing was begun")
        XCTAssertThrowsError(try session.conclude(json: Data("{\"endedBy\": \"schedule\"}".utf8)))
    }

    func testAnInvitationIsReadFromEitherFormOfItsLink() throws {
        let sent = Invitation.example(policy: .allowed, level: .full)
        XCTAssertEqual(try Invitation(link: sent.asLink()), sent)
        XCTAssertEqual(try Invitation(link: sent.asLink(start: "https://sapiens.example/join/#")), sent)
    }

    func testAnInvitationWithALogoIsReadFromItsLinkAndItsImageIsGiven() throws {
        let png = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP4z8DwHwAFAAH/q842iQAAAABJRU5ErkJggg=="
        let sent = Invitation.example(logo: "data:image/png;base64,\(png)")
        let read = try Invitation(link: sent.asLink())
        XCTAssertEqual(read, sent)
        XCTAssertEqual(read.logoImageData, Data(base64Encoded: png))
        XCTAssertNil(Invitation.example().logoImageData)
    }

    func testAnInvitationWithNoLogoIsWrittenWithANullLogo() throws {
        let written = try XCTUnwrap(JSONSerialization.jsonObject(with: JSONEncoder().encode(Invitation.example())) as? [String: Any])
        XCTAssertTrue(written["logo"] is NSNull, "no logo is written as null, not left out")
    }

    func testAnInvitationWithALogoTheCoreRefusesIsRefused() throws {
        XCTAssertThrowsError(try Invitation(link: Invitation.example(logo: "data:image/gif;base64,R0lGODlh").asLink())) { error in
            XCTAssertTrue(String(describing: error).contains("logo must be an image/png or an image/webp image"), "\(error)")
        }
    }

    func testALinkThatDoesNotCarryAValidInvitationIsRefusedWithItsReasonAndProblems() throws {
        XCTAssertThrowsError(try Invitation(link: "https://example.com/")) { error in
            XCTAssertEqual(error as? LinkRefusal, LinkRefusal(reason: .missing, problems: ["the link is not an invitation link"]))
        }
        XCTAssertThrowsError(try Invitation(link: Invitation.example(minutes: 481).asLink())) { error in
            let refusal = error as? LinkRefusal
            XCTAssertEqual(refusal?.reason, .invalid)
            XCTAssertTrue(refusal?.problems.contains { $0.contains("minutes must be 5 to 480") } ?? false, "\(error)")
        }
        XCTAssertThrowsError(try Invitation(link: Invitation.example(version: 2).asLink())) { error in
            XCTAssertEqual((error as? LinkRefusal)?.reason, .unknownVersion)
        }
    }

    func testEveryKindOfSignatureIsUnderstood() throws {
        let line = { (signature: Signature) -> [String] in
            let lastSecond = try self.evidenceOfTheLastSecond(afterSeconds: 12, answeringOriginsWith: self.originWithEveryFieldSet(signature))
            let evidence = try XCTUnwrap(lastSecond.apps.first { $0.name == "Helper" }?.finding?.evidence)
            return evidence.map(\.seen).filter { $0.localizedCaseInsensitiveContains("signed") }
        }
        XCTAssertEqual(try line(.unsigned), ["Not signed by any developer"])
        XCTAssertEqual(try line(.selfSigned).count, 1)
        XCTAssertEqual(try line(.developer), [])
        XCTAssertEqual(try line(.unknown), [], "an origin that could not be read is not held against the app")
    }

    func testAnOriginWithNothingKnownIsAccepted() throws {
        let evidence = try evidenceOfTheLastSecond(afterSeconds: 12, answeringOriginsWith: Origin())
        XCTAssertEqual(evidence.apps.first { $0.name == "Helper" }?.finding?.level, .hiddenAssistant)
    }

    func testBeginningASessionSaysAfterHowManySecondsItsMinutesRunOutAndARehearsalHasNone() throws {
        let session = CoreSession(writtenBy: .example)
        let invitation = Invitation.example()
        let begun = try session.begin(invitation: invitation, startedAt: Date(timeIntervalSince1970: 0), isRehearsal: false)
        XCTAssertEqual(begun.secondsUntilItsMinutesRunOut, Int(invitation.minutes) * 60)
        let rehearsal = try session.begin(invitation: invitation, startedAt: Date(timeIntervalSince1970: 0), isRehearsal: true)
        XCTAssertNil(rehearsal.secondsUntilItsMinutesRunOut)
    }

    func testABuildWhoseVersionAReportCannotHoldIsRefusedBeforeTheSessionBegins() {
        for writer in [ReportWriter(version: "1.0 RC", build: "6"), ReportWriter(version: "0.1", build: "6 (beta)"), ReportWriter(version: "", build: "1")] {
            let session = CoreSession(writtenBy: writer)
            XCTAssertThrowsError(try session.begin(invitation: .example(), startedAt: Date(timeIntervalSince1970: 0), isRehearsal: false)) { error in
                guard case CoreCall.Failure.refused(let reason) = error else { return XCTFail("\(error)") }
                XCTAssertTrue(reason.hasPrefix("This copy of Sapiens states its version in a way a report cannot hold"), reason)
            }
            XCTAssertThrowsError(try session.conclude(endedAt: Date(timeIntervalSince1970: 60), endedBy: .candidate), "nothing was begun")
        }
    }

    func testARefusalThatAsksForTheRulesToRestartIsToldApartFromAnyOther() {
        let untilTheRulesRestart = CoreCall.Reply(bytes: Data(#"{"error": "an earlier call failed", "rulesMustRestart": true}"#.utf8))
        XCTAssertThrowsError(try untilTheRulesRestart.read(CoreSession.Begun.self)) { error in
            guard case CoreCall.Failure.refusedUntilTheRulesRestart("an earlier call failed") = error else { return XCTFail("\(error)") }
        }
        let refused = CoreCall.Reply(bytes: Data(#"{"error": "the begin request is not valid"}"#.utf8))
        XCTAssertThrowsError(try refused.read(CoreSession.Begun.self)) { error in
            guard case CoreCall.Failure.refused("the begin request is not valid") = error else { return XCTFail("\(error)") }
        }
    }

    func testTheLevelARehearsalWithNoInvitationIsObservedAtIsTheCores() throws {
        let session = CoreSession(writtenBy: .example)
        XCTAssertEqual(try session.begin(invitation: nil, startedAt: Date(timeIntervalSince1970: 0), isRehearsal: true).level, .standard)
        XCTAssertEqual(try session.begin(invitation: .example(level: .full), startedAt: Date(timeIntervalSince1970: 0), isRehearsal: true).level,
                       .full)
    }

    func testRestartingTheRulesKeepsTheSessionAndSaysWhatWasLost() throws {
        let session = CoreSession(writtenBy: .example)
        let invitation = Invitation.example()
        try session.begin(invitation: invitation, startedAt: Date(timeIntervalSince1970: 0), isRehearsal: false)
        _ = try evidenceOfTheLastSecond(afterSeconds: 12, answeringOriginsWith: originWithEveryFieldSet(), in: session)
        session.restartRules()
        let firstSecondAfter = try session.observe(.quietWithTheNetworkInView(), environment: .withNothingOutOfView())
        XCTAssertEqual(firstSecondAfter.notCovered.map(\.what), ["The evidence rules"])
        XCTAssertEqual(firstSecondAfter.apps.count, 0)

        let concluded = try session.conclude(endedAt: Date(timeIntervalSince1970: 13), endedBy: .candidate)
        XCTAssertEqual(concluded.report.invitation, invitation)
        XCTAssertEqual(concluded.report.session.secondsCovered, 1)
        XCTAssertEqual(concluded.report.notCovered.map(\.detail),
                       ["Restarted after an error, 12s into the session. What was seen before then is not in this report.",
                        "No camera was found on this computer, so whether one was on is not known."])
    }

    func testARequestTheCoreCannotReadComesBackAsAnError() {
        let session = CoreSession(writtenBy: .example)
        XCTAssertThrowsError(try session.observe(json: Data("{\"snapshot\": {\"focussedApp\": \"x\"}}".utf8))) { error in
            guard case CoreCall.Failure.refused(let reason) = error else { return XCTFail("\(error)") }
            XCTAssertTrue(reason.contains("focussedApp"), reason)
        }
        XCTAssertThrowsError(try session.observe(json: Data("{\"snapshot\": {\"focusedApp\": \"x\"}}".utf8))) { error in
            guard case CoreCall.Failure.refused(let reason) = error else { return XCTFail("\(error)") }
            XCTAssertTrue(reason.contains("isNetworkVisible"), "a coverage fact left out is refused, not assumed: \(reason)")
        }
        XCTAssertThrowsError(try session.learn(json: Data("{\"origins\": {\"x\": {\"launchedBy\": \"y\"}}}".utf8)))
        XCTAssertThrowsError(try session.learn(json: Data("not json".utf8)))
        XCTAssertThrowsError(try session.observe(json: Data()))
    }

    func testCountsAsLargeAsTheAppCanSendAreAccepted() throws {
        var snapshot = SecondSnapshot.quietWithTheNetworkInView()
        snapshot.focusedApp = "Editor"
        snapshot.input = InputCounts(keys: .max, clicks: .max, scrolls: .max)
        snapshot.connections = ["Editor": ConnectionBurst(count: .max, destinations: [])]
        let session = CoreSession(writtenBy: .example)
        for _ in 0..<3 {
            let report = try session.observe(snapshot, environment: .withNothingOutOfView(displayCount: .max))
            XCTAssertEqual(report.apps.first?.usage, .activeUse)
        }
    }

    func testATotalThatWentBackwardsCountsAsNothingNew() {
        let earlier = InputTotals(keys: 100, clicks: 5, scrolls: 7)
        let delta = InputTotals(keys: 103, clicks: 9, scrolls: 2).since(earlier)
        XCTAssertEqual([delta.keys, delta.clicks, delta.scrolls], [3, 4, 0])
    }

    func testTheCoreReportsItsVersion() {
        XCTAssertFalse(CoreVersion.current.isEmpty)
    }
}
