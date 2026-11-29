// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

final class NetworkObserverRegistration: NSObject {
    struct ReportedConnection {
        let signingID: String
        let appPath: String
        let pid: Int32
        let destination: String
    }

    private static let secondsBetweenConnectionAttempts: TimeInterval = 5

    private(set) var isRegistered = false

    private let whenAConnectionIsReported: (ReportedConnection) -> Void
    private var isWanted = false
    private var connection: NSXPCConnection?
    private var retryTimer: Timer?

    init(whenAConnectionIsReported: @escaping (ReportedConnection) -> Void) {
        self.whenAConnectionIsReported = whenAConnectionIsReported
    }

    func start() {
        isWanted = true
        connect()
        retryConnectingWhileTheExtensionIsAway()
    }

    func stop() {
        isWanted = false
        retryTimer?.invalidate()
        retryTimer = nil
        disconnect()
    }

    private func retryConnectingWhileTheExtensionIsAway() {
        retryTimer?.invalidate()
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
}

extension NetworkObserverRegistration: NetworkExtensionClient {
    func newConnection(signingID: String, appPath: String, pid: Int32, destination: String) {
        DispatchQueue.main.async {
            guard self.isWanted else { return }
            self.whenAConnectionIsReported(ReportedConnection(signingID: signingID, appPath: appPath, pid: pid, destination: destination))
        }
    }
}
