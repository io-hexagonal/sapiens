// SPDX-License-Identifier: AGPL-3.0-only
import AppKit
import NetworkExtension
import Observation
import SystemExtensions

@Observable
final class NetworkCollector: NSObject, Collector {
    enum State: Equatable {
        case unknown
        case notInstalled
        case needsApproval
        case filterOn
        case receivingReports
        case failed(String)

        var label: String {
            switch self {
            case .unknown: "Checking…"
            case .notInstalled: "Not installed"
            case .needsApproval: "Waiting for approval in System Settings"
            case .filterOn: "Installed (reports while a session is running)"
            case .receivingReports: "Receiving reports"
            case .failed(let message): "Error: \(message)"
            }
        }
    }

    private static let secondsBetweenConnectionAttempts: TimeInterval = 5

    private(set) var state: State = .unknown

    @ObservationIgnored private let store: ActivityStore
    @ObservationIgnored private var isCollecting = false
    @ObservationIgnored private var connection: NSXPCConnection?
    @ObservationIgnored private var retryTimer: Timer?
    @ObservationIgnored private var removing = false
    @ObservationIgnored private var hasOfferedThisBuildsExtensionToTheSystem = false
    @ObservationIgnored private var positionInStoreByConnectionKey: [String: Int] = [:]
    @ObservationIgnored private var appNames: [String: String] = [:]
    @ObservationIgnored private var burstByAppSinceLastDrain: [String: ConnectionBurst] = [:]

    init(store: ActivityStore) {
        self.store = store
        super.init()
        refreshState()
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
        refreshState()
    }

    var isReceivingReports: Bool { isCollecting && state == .receivingReports }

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

    func install() {
        removing = false
        let request = OSSystemExtensionRequest.activationRequest(forExtensionWithIdentifier: NetworkIPC.extensionBundleID,
                                                                 queue: .main)
        request.delegate = self
        OSSystemExtensionManager.shared.submitRequest(request)
    }

    func remove() {
        removing = true
        disconnect()
        let manager = NEFilterManager.shared()
        manager.loadFromPreferences { _ in
            manager.removeFromPreferences { _ in
                let request = OSSystemExtensionRequest.deactivationRequest(forExtensionWithIdentifier: NetworkIPC.extensionBundleID,
                                                                           queue: .main)
                request.delegate = self
                OSSystemExtensionManager.shared.submitRequest(request)
            }
        }
    }

    func refreshState() {
        let manager = NEFilterManager.shared()
        manager.loadFromPreferences { [weak self] _ in
            DispatchQueue.main.async {
                guard let self, self.state != .needsApproval, self.connection == nil else { return }
                self.state = manager.isEnabled ? .filterOn : .notInstalled
                if manager.isEnabled { self.replaceTheInstalledExtensionOnceIfThisBuildDiffers() }
            }
        }
    }

    private func replaceTheInstalledExtensionOnceIfThisBuildDiffers() {
        guard !hasOfferedThisBuildsExtensionToTheSystem else { return }
        hasOfferedThisBuildsExtensionToTheSystem = true
        install()
    }

    private func enableFilter() {
        let manager = NEFilterManager.shared()
        manager.loadFromPreferences { [weak self] error in
            if let error { return self?.fail(error) ?? () }
            if manager.providerConfiguration == nil {
                let configuration = NEFilterProviderConfiguration()
                configuration.filterSockets = true
                configuration.filterPackets = false
                manager.providerConfiguration = configuration
                manager.localizedDescription = "Sapiens"
            }
            manager.isEnabled = true
            manager.saveToPreferences { error in
                DispatchQueue.main.async {
                    guard let self else { return }
                    if let error { return self.fail(error) }
                    self.state = .filterOn
                    if self.isCollecting { self.connect() }
                }
            }
        }
    }

    private func fail(_ error: Error) {
        DispatchQueue.main.async { self.state = .failed(error.localizedDescription) }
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
                self.refreshState()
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
                self.state = .receivingReports
            }
        }
    }

    private func disconnect() {
        let connection = self.connection
        self.connection = nil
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

extension NetworkCollector: OSSystemExtensionRequestDelegate {
    func request(_ request: OSSystemExtensionRequest, actionForReplacingExtension existing: OSSystemExtensionProperties,
                 withExtension ext: OSSystemExtensionProperties) -> OSSystemExtensionRequest.ReplacementAction {
        let installedVersionIsThisBuilds = existing.bundleVersion == ext.bundleVersion
            && existing.bundleShortVersion == ext.bundleShortVersion
        return installedVersionIsThisBuilds ? .cancel : .replace
    }

    func requestNeedsUserApproval(_ request: OSSystemExtensionRequest) {
        state = .needsApproval
    }

    func request(_ request: OSSystemExtensionRequest, didFinishWithResult result: OSSystemExtensionRequest.Result) {
        if removing {
            removing = false
            state = .notInstalled
        } else {
            enableFilter()
        }
    }

    func request(_ request: OSSystemExtensionRequest, didFailWithError error: Error) {
        removing = false
        let isOurOwnRefusalToReplaceACurrentExtension = (error as? OSSystemExtensionError)?.code == .requestCanceled
        if isOurOwnRefusalToReplaceACurrentExtension { return refreshState() }
        state = .failed(error.localizedDescription)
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
