// SPDX-License-Identifier: AGPL-3.0-only
#if DEBUG
import Foundation

extension PreviewFixtures {
    private static let secondsPlayed = 150
    private static let secondTheSecondDisplayIsPluggedIn = 90
    private static let appsOnTheDesk = ["Code", "Meeting", "Vault", "Safari", "Notes", "Music"]

    static let liveAtTheDesk = played(under: invitation(level: .full), isRehearsal: true) { _ in
        (desk(isNetworkVisible: true), machine(displays: 1))
    }

    static let liveAtTheDeskWithNoInvitation = played(under: nil, isRehearsal: true) { _ in
        (desk(isNetworkVisible: false), machine(displays: 1))
    }

    static let liveWithAHiddenAssistant = played(under: invitation(level: .full), isRehearsal: true,
                                                 origins: ["Helper": Origin(location: "~/Downloads/Helper.app", signature: .unsigned,
                                                                            isInUnusualPlace: true)]) { _ in
        (hiddenAssistant, machine(displays: 1))
    }

    static let liveWhenASecondDisplayIsPluggedIn = played(under: invitation(level: .standard), isRehearsal: false) { second in
        (desk(isNetworkVisible: false), machine(displays: second < secondTheSecondDisplayIsPluggedIn ? 1 : 2))
    }

    private static func desk(isNetworkVisible: Bool) -> SecondSnapshot {
        var snapshot = SecondSnapshot(isNetworkVisible: isNetworkVisible)
        snapshot.windows = [
            WindowFact(app: "Code", width: 1200, height: 800),
            WindowFact(app: "Meeting", width: 1200, height: 800),
            WindowFact(app: "Meeting", width: 480, height: 60, isNormalLevel: false, isHiddenFromCapture: true),
            WindowFact(app: "Vault", width: 600, height: 420, isHiddenFromCapture: true),
            WindowFact(app: "Safari", width: 1200, height: 800),
            WindowFact(app: "Notes", width: 800, height: 600),
        ]
        snapshot.focusedApp = "Code"
        snapshot.input = InputCounts(keys: 4, clicks: 1)
        snapshot.cpuByApp = ["Code": 18]
        snapshot.microphoneApps = ["Meeting"]
        snapshot.playingApps = ["Meeting", "Music"]
        if isNetworkVisible { snapshot.connections = ["Code": ConnectionBurst(count: 1, destinations: ["api.githubcopilot.com"])] }
        return snapshot
    }

    private static var hiddenAssistant: SecondSnapshot {
        var snapshot = SecondSnapshot(isNetworkVisible: true)
        snapshot.windows = [
            WindowFact(app: "Helper", width: 480, height: 320, isNormalLevel: false, isHiddenFromCapture: true),
            WindowFact(app: "Meeting", width: 1200, height: 800),
            WindowFact(app: "Code", width: 1200, height: 800),
        ]
        snapshot.focusedApp = "Code"
        snapshot.input = InputCounts(keys: 3)
        snapshot.microphoneApps = ["Helper", "Meeting"]
        snapshot.playingApps = ["Meeting"]
        snapshot.cpuByApp = ["Helper": 12]
        snapshot.connections = ["Helper": ConnectionBurst(count: 2, destinations: ["api.deepgram.com", "api.openai.com"])]
        return snapshot
    }

    private static func machine(displays: UInt32) -> MachineEnvironment {
        MachineEnvironment(canReadKeyboardFocus: true, canReadWhetherWindowsHideFromCapture: true, displayCount: displays,
                           isMirrored: false, isVirtualMachine: false)
    }

    private static func played(under invitation: Invitation?, isRehearsal: Bool, origins: [String: Origin] = [:],
                               second: (Int) -> (SecondSnapshot, MachineEnvironment)) -> LiveEvidence {
        let session = CoreSession()
        var live = LiveEvidence(appsSeenInsideAnAppBundle: Set(appsOnTheDesk))
        do {
            _ = try session.begin(invitation: invitation, startedAt: startedAt, isRehearsal: isRehearsal)
            for index in 0..<secondsPlayed {
                let (snapshot, environment) = second(index)
                let evidence = try session.learnOrigins(wantedIn: session.observe(snapshot, environment: environment)) {
                    origins[$0] ?? Origin(signature: .developer)
                }
                live.apps = evidence.apps
                live.notCovered = evidence.notCovered
                if live.notCoveredInTheFirstSecond == nil { live.notCoveredInTheFirstSecond = evidence.notCovered }
            }
        } catch {
            fatalError("The live evidence could not be played through the core: \(error)")
        }
        return live
    }
}
#endif
