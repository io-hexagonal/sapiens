// SPDX-License-Identifier: AGPL-3.0-only
#if DEBUG
import Foundation

extension PreviewFixtures {
    private static let secondsPlayed = 150
    private static let secondTheSecondDisplayIsPluggedIn = 90

    static let coverageBeforeTheFirstSecond = LiveCoverage()

    static let coverageAtTheDesk = played(under: invitation(level: .full), isRehearsal: true) { _ in
        (desk(isNetworkVisible: true), machine(displays: 1))
    }

    static let coverageAtTheDeskWithNoInvitation = played(under: nil, isRehearsal: true) { _ in
        (desk(isNetworkVisible: false), machine(displays: 1))
    }

    static let coverageWithASecondDisplayInARehearsal = played(under: invitation(level: .full), isRehearsal: true) { _ in
        (desk(isNetworkVisible: true), machine(displays: 2))
    }

    static let coverageWhenASecondDisplayIsPluggedIn = played(under: invitation(level: .standard), isRehearsal: false) { second in
        (desk(isNetworkVisible: false), machine(displays: second < secondTheSecondDisplayIsPluggedIn ? 1 : 2))
    }

    static let coverageOfAFullSession = played(under: invitation(level: .full), isRehearsal: false) { _ in
        (desk(isNetworkVisible: true), machine(displays: 1))
    }

    private static func desk(isNetworkVisible: Bool) -> SecondSnapshot {
        var snapshot = SecondSnapshot(isNetworkVisible: isNetworkVisible)
        snapshot.windows = [WindowFact(app: "Code", width: 1200, height: 800), WindowFact(app: "Meeting", width: 1200, height: 800)]
        snapshot.focusedApp = "Code"
        snapshot.input = InputCounts(keys: 4, clicks: 1)
        return snapshot
    }

    private static func machine(displays: UInt32) -> MachineEnvironment {
        MachineEnvironment(canReadKeyboardFocus: true, canReadWhetherWindowsHideFromCapture: true, displayCount: displays, isMirrored: false, isVirtualMachine: false)
    }

    private static func played(under invitation: Invitation?, isRehearsal: Bool,
                               second: (Int) -> (SecondSnapshot, MachineEnvironment)) -> LiveCoverage {
        let session = CoreSession(writtenBy: PreviewFixtures.writerOfReports)
        var coverage = LiveCoverage()
        do {
            _ = try session.begin(invitation: invitation, startedAt: startedAt, isRehearsal: isRehearsal)
            for index in 0..<secondsPlayed {
                let (snapshot, environment) = second(index)
                let evidence = try session.learnOrigins(wantedIn: session.observe(snapshot, environment: environment)) { _ in
                    Origin(signature: .developer)
                }
                coverage.notCovered = evidence.notCovered
                if coverage.notCoveredInTheFirstSecond == nil { coverage.notCoveredInTheFirstSecond = evidence.notCovered }
            }
        } catch {
            fatalError("The coverage could not be played through the core: \(error)")
        }
        return coverage
    }
}
#endif
