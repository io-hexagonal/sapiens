// SPDX-License-Identifier: AGPL-3.0-only
#if DEBUG
import Foundation

extension PreviewFixtures {
    private struct Desk {
        var isNetworkVisible: Bool
        var hasAHiddenAssistant = false
    }

    private static let secondsOfASession = 2569
    private static let secondsOfARehearsal = 187
    private static let secondsBetweenTheEditorsCalls = 30
    private static let secondsTheSecondDisplayIsConnected = 1500..<2220
    private static let appInFrontFromEachSecond = [(0, "Code"), (840, "Meeting"), (1140, "Code"), (1980, "Safari"), (2160, "Code")]
    private static let originOfTheHelper = Origin(location: "~/Downloads/Helper.app", signature: .unsigned, isInUnusualPlace: true)

    static let reportOfASession = reportPlayed(under: invitation(level: .full), isRehearsal: false, seconds: secondsOfASession,
                                               desk: Desk(isNetworkVisible: true))

    static let reportOfAStandardSession = reportPlayed(under: invitation(level: .standard), isRehearsal: false,
                                                               seconds: secondsOfASession,
                                                               desk: Desk(isNetworkVisible: false))

    static let reportOfARehearsal = reportPlayed(under: invitation(level: .full), isRehearsal: true, seconds: secondsOfARehearsal,
                                                 desk: Desk(isNetworkVisible: true, hasAHiddenAssistant: true))

    static let reportOfARehearsalWithNoInvitation = reportPlayed(under: nil, isRehearsal: true, seconds: secondsOfARehearsal,
                                                                 desk: Desk(isNetworkVisible: false, hasAHiddenAssistant: true))

    static let reportFile = URL(fileURLWithPath: "/Users/candidate/Library/Application Support/Sapiens/Reports")
        .appendingPathComponent(ReportFiles.fileName(of: reportOfASession.report))

    static let rehearsalFile = URL(fileURLWithPath: "/Users/candidate/Library/Application Support/Sapiens/Rehearsals")
        .appendingPathComponent(ReportFiles.fileName(of: reportOfARehearsal.report))

    private static func snapshot(at second: Int, on desk: Desk) -> SecondSnapshot {
        var snapshot = SecondSnapshot(isNetworkVisible: desk.isNetworkVisible)
        snapshot.windows = [
            WindowFact(app: "Code", width: 1200, height: 800),
            WindowFact(app: "Meeting", width: 1200, height: 800),
            WindowFact(app: "Meeting", width: 480, height: 60, isNormalLevel: false, isHiddenFromCapture: true),
            WindowFact(app: "Vault", width: 600, height: 420, isHiddenFromCapture: true),
            WindowFact(app: "Safari", width: 1200, height: 800),
            WindowFact(app: "Notes", width: 800, height: 600),
        ]
        snapshot.focusedApp = appInFrontFromEachSecond.last { $0.0 <= second }?.1
        snapshot.input = InputCounts(keys: 4, clicks: 1)
        snapshot.cpuByApp = ["Code": 18]
        snapshot.microphoneApps = ["Meeting"]
        snapshot.playingApps = ["Meeting", "Music"]
        if desk.isNetworkVisible, second % secondsBetweenTheEditorsCalls == 0 {
            snapshot.connections["Code"] = ConnectionBurst(count: 1, destinations: ["api.githubcopilot.com"])
        }
        if desk.hasAHiddenAssistant {
            snapshot.windows.append(WindowFact(app: "Helper", width: 480, height: 320, isNormalLevel: false, isHiddenFromCapture: true))
            snapshot.microphoneApps.append("Helper")
            snapshot.cpuByApp["Helper"] = 12
            if desk.isNetworkVisible {
                snapshot.connections["Helper"] = ConnectionBurst(count: 2, destinations: ["api.deepgram.com", "api.openai.com"])
            }
        }
        return snapshot
    }

    private static func machine(at second: Int) -> MachineEnvironment {
        MachineEnvironment(canReadKeyboardFocus: true, canCountInput: true, canReadWhetherWindowsHideFromCapture: true, canReadSoundInputs: true,
                           canReadCameras: true, displayCount: secondsTheSecondDisplayIsConnected.contains(second) ? 2 : 1, isMirrored: false, isVirtualMachine: false)
    }

    private static func reportPlayed(under invitation: Invitation?, isRehearsal: Bool, seconds: Int,
                                  desk: Desk) -> CoreSession.ConcludedSession {
        let session = CoreSession(writtenBy: PreviewFixtures.writerOfReports)
        do {
            try session.begin(invitation: invitation, startedAt: endsAt.addingTimeInterval(-TimeInterval(seconds)),
                              isRehearsal: isRehearsal)
            for second in 0..<seconds {
                _ = try session.learnOrigins(wantedIn: session.observe(snapshot(at: second, on: desk), environment: machine(at: second))) {
                    $0 == "Helper" ? originOfTheHelper : Origin(signature: .developer)
                }
            }
            return try session.conclude(endedAt: endsAt, endedBy: .schedule)
        } catch {
            fatalError("The report could not be played through the core: \(error)")
        }
    }
}
#endif
