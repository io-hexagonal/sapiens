// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

final class NetworkCollector {
    struct Connections {
        var byApp: [String: ConnectionBurst] = [:]
        var ofProgramsThatCouldNotBeNamed: UInt32 = 0
    }

    private var connectionsSinceLastDrain = Connections()
    private let pathOfTheProgram: (_ pid: Int32) -> String
    private let nameInTheProcessTable: (_ pid: Int32) -> String?
    private let isTheFilterOn: () -> Bool
    private lazy var registration = NetworkObserverRegistration { [weak self] in self?.add($0) }

    init(pathOfTheProgram: @escaping (_ pid: Int32) -> String = RunningProcesses.path(pid:),
         nameInTheProcessTable: @escaping (_ pid: Int32) -> String? = RunningProcesses.nameInTheProcessTable(pid:),
         isTheFilterOn: @escaping () -> Bool) {
        self.pathOfTheProgram = pathOfTheProgram
        self.nameInTheProcessTable = nameInTheProcessTable
        self.isTheFilterOn = isTheFilterOn
    }

    func start() {
        connectionsSinceLastDrain = Connections()
        registration.start()
    }

    func stop() {
        registration.stop()
    }

    var isReceivingReports: Bool {
        Self.areConnectionsReported(isRegisteredWithTheExtension: registration.isRegistered, isTheFilterOn: isTheFilterOn())
    }

    static func areConnectionsReported(isRegisteredWithTheExtension: Bool, isTheFilterOn: Bool) -> Bool {
        isRegisteredWithTheExtension && isTheFilterOn
    }

    func drainConnections() -> Connections {
        defer { connectionsSinceLastDrain = Connections() }
        return connectionsSinceLastDrain
    }

    func add(_ reported: NetworkObserverRegistration.ReportedConnection) {
        let hasAProcess = reported.pid > 0
        let path = reported.programPath.isEmpty && hasAProcess ? pathOfTheProgram(reported.pid) : reported.programPath
        guard let app = AppIdentity.name(ofProgramAt: path, namedInTheProcessTable: hasAProcess ? nameInTheProcessTable(reported.pid) : nil) else {
            connectionsSinceLastDrain.ofProgramsThatCouldNotBeNamed &+= 1
            return
        }
        connectionsSinceLastDrain.byApp[app, default: ConnectionBurst()].count += 1
        if !reported.destination.isEmpty { connectionsSinceLastDrain.byApp[app]?.destinations.append(reported.destination) }
    }
}
