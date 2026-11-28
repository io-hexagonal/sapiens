// SPDX-License-Identifier: AGPL-3.0-only
import Foundation
import Observation

@Observable
final class NetworkCollector: NSObject, Collector {
    private static let secondsBetweenConnectionAttempts: TimeInterval = 5

    private var isRegistered = false

    @ObservationIgnored private let store: ActivityStore
    @ObservationIgnored private var isCollecting = false
    @ObservationIgnored private var connection: NSXPCConnection?
    @ObservationIgnored private var retryTimer: Timer?
    @ObservationIgnored private var positionInStoreByConnectionKey: [String: Int] = [:]
    @ObservationIgnored private var burstByAppSinceLastDrain: [String: ConnectionBurst] = [:]

    init(store: ActivityStore) {
        self.store = store
        super.init()
    }

    func start() {
        isCollecting = true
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

    private func record(appID: String, appPath: String, host: String, port: String, direction: String, transport: String) {
        let now = Date()
        let name = appName(appID: appID, path: appPath)
        addToTheBurst(of: name, host: host)
        let key = [name, host, port, direction, transport].joined(separator: "|")
        if let position = positionInStoreByConnectionKey[key], store.networkConnections.indices.contains(position),
           store.networkConnections[position].appName == name, store.networkConnections[position].host == host {
            countOneMoreConnection(at: position, seenAt: now)
            return
        }
        let today = Calendar.current.startOfDay(for: now)
        let positionOfTodaysRecordWhenTheIndexIsStale = store.networkConnections.firstIndex(where: {
            $0.appName == name && $0.host == host && $0.port == port && $0.direction == direction
                && $0.transport == transport && $0.firstSeen >= today
        })
        if let position = positionOfTodaysRecordWhenTheIndexIsStale {
            countOneMoreConnection(at: position, seenAt: now)
            positionInStoreByConnectionKey[key] = position
            return
        }
        store.networkConnections.append(NetworkConnection(appID: appID, appName: name, host: host,
                                                          port: port, direction: direction, transport: transport,
                                                          count: 1, firstSeen: now, lastSeen: now))
        positionInStoreByConnectionKey[key] = store.networkConnections.count - 1
    }

    private func addToTheBurst(of app: String, host: String) {
        burstByAppSinceLastDrain[app, default: ConnectionBurst()].count += 1
        if !host.isEmpty { burstByAppSinceLastDrain[app]?.destinations.append(host) }
    }

    private func countOneMoreConnection(at position: Int, seenAt now: Date) {
        store.networkConnections[position].count += 1
        store.networkConnections[position].lastSeen = now
    }

    private func appName(appID: String, path: String) -> String {
        AppIdentity.name(forPath: path) ?? appID
    }
}

extension NetworkCollector: NetworkExtensionClient {
    func newConnection(appID: String, appPath: String, pid: Int32, host: String, port: String, direction: String, transport: String) {
        DispatchQueue.main.async {
            guard self.isCollecting else { return }
            let extensionSandboxCouldNotReadTheProgram = appPath.isEmpty && pid > 0
            let path = extensionSandboxCouldNotReadTheProgram ? AppIdentity.path(pid: pid) : appPath
            self.record(appID: appID, appPath: path, host: host, port: port, direction: direction, transport: transport)
        }
    }
}
