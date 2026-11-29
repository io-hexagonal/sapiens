// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

final class NetworkCollector: NSObject, Collector {
    private static let secondsBetweenConnectionAttempts: TimeInterval = 5

    private var isRegistered = false
    private var isCollecting = false
    private var connection: NSXPCConnection?
    private var retryTimer: Timer?
    private var burstByAppSinceLastDrain: [String: ConnectionBurst] = [:]

    private(set) var hasSeenAConnection = false

    func start() {
        isCollecting = true
        hasSeenAConnection = false
        burstByAppSinceLastDrain = [:]
        connect()
        retryConnectingWhileTheExtensionIsAway()
    }

    func stop() {
        isCollecting = false
        retryTimer?.invalidate()
        retryTimer = nil
        disconnect()
    }

    var isReceivingReports: Bool { isCollecting && isRegistered }

    func drainConnections() -> [String: ConnectionBurst] {
        defer { burstByAppSinceLastDrain = [:] }
        return burstByAppSinceLastDrain
    }

    private func retryConnectingWhileTheExtensionIsAway() {
        retryTimer = Timer.repeating(every: Self.secondsBetweenConnectionAttempts) { [weak self] in
            guard let self, self.connection == nil else { return }
            self.connect()
        }
    }

    private func connect() {
        guard connection == nil else { return }
        let connection = NSXPCConnection(machServiceName: NetworkIPC.machServiceName, options: [])
        connection.exportedInterface = NSXPCInterface(with: NetworkExtensionClient.self)
        connection.exportedObject = self
        connection.remoteObjectInterface = NSXPCInterface(with: NetworkExtensionService.self)
        let dropped: () -> Void = { [weak self, weak connection] in
            DispatchQueue.main.async {
                guard let self, self.connection === connection else { return }
                self.connection?.invalidate()
                self.connection = nil
                self.isRegistered = false
            }
        }
        connection.invalidationHandler = dropped
        connection.interruptionHandler = dropped
        connection.resume()
        self.connection = connection

        let service = connection.remoteObjectProxyWithErrorHandler { _ in dropped() } as? NetworkExtensionService
        service?.register { [weak self, weak connection] _ in
            DispatchQueue.main.async {
                guard let self, self.connection === connection else { return }
                self.isRegistered = true
            }
        }
    }

    private func disconnect() {
        let connection = self.connection
        self.connection = nil
        isRegistered = false
        connection?.invalidate()
    }

    private func addToTheBurst(of app: String, destination: String) {
        burstByAppSinceLastDrain[app, default: ConnectionBurst()].count += 1
        if !destination.isEmpty { burstByAppSinceLastDrain[app]?.destinations.append(destination) }
    }

    private func appName(signingID: String, path: String) -> String {
        AppIdentity.name(forPath: path) ?? signingID
    }
}

extension NetworkCollector: NetworkExtensionClient {
    func newConnection(signingID: String, appPath: String, pid: Int32, destination: String) {
        DispatchQueue.main.async {
            guard self.isCollecting else { return }
            self.hasSeenAConnection = true
            let extensionSandboxCouldNotReadTheProgram = appPath.isEmpty && pid > 0
            let path = extensionSandboxCouldNotReadTheProgram ? AppIdentity.path(pid: pid) : appPath
            self.addToTheBurst(of: self.appName(signingID: signingID, path: path), destination: destination)
        }
    }
}
