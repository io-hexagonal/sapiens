// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

final class NetworkCollector: Collector {
    private var burstByAppSinceLastDrain: [String: ConnectionBurst] = [:]
    private lazy var registration = NetworkObserverRegistration { [weak self] in self?.addToTheBurstOfItsApp($0) }

    func start() {
        burstByAppSinceLastDrain = [:]
        registration.start()
    }

    func stop() {
        registration.stop()
    }

    var isReceivingReports: Bool { registration.isRegistered }

    func drainConnections() -> [String: ConnectionBurst] {
        defer { burstByAppSinceLastDrain = [:] }
        return burstByAppSinceLastDrain
    }

    private func addToTheBurstOfItsApp(_ reported: NetworkObserverRegistration.ReportedConnection) {
        let extensionSandboxCouldNotReadTheProgram = reported.appPath.isEmpty && reported.pid > 0
        let path = extensionSandboxCouldNotReadTheProgram ? AppIdentity.path(pid: reported.pid) : reported.appPath
        let app = AppIdentity.name(forPath: path) ?? reported.signingID
        burstByAppSinceLastDrain[app, default: ConnectionBurst()].count += 1
        if !reported.destination.isEmpty { burstByAppSinceLastDrain[app]?.destinations.append(reported.destination) }
    }
}
