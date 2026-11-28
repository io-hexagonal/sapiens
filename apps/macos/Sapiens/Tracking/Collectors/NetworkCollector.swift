// SPDX-License-Identifier: AGPL-3.0-only
import AppKit
import NetworkExtension
import Observation
import SystemExtensions

/// Records which apps open network connections, and to where.
/// The data comes from the Sapiens network extension (a system extension the user
/// installs and approves once). This class installs / removes that extension and,
/// while clocked in, receives its reports and adds them to the store.
@Observable
final class NetworkCollector: NSObject, Collector, OSSystemExtensionRequestDelegate, NetworkExtensionClient {
    enum State: Equatable {
        case unknown
        case notInstalled
        case needsApproval
        case installed            // filter is on, not clocked in
        case receiving            // clocked in and connected to the extension
        case failed(String)

        var label: String {
            switch self {
            case .unknown: "Checking…"
            case .notInstalled: "Not installed"
            case .needsApproval: "Waiting for approval in System Settings"
            case .installed: "Installed (records while clocked in)"
            case .receiving: "Tracking"
            case .failed(let message): "Error: \(message)"
            }
        }
    }

    private(set) var state: State = .unknown

    @ObservationIgnored private let store: ActivityStore
    @ObservationIgnored private var tracking = false
    @ObservationIgnored private var connection: NSXPCConnection?
    @ObservationIgnored private var retryTimer: Timer?
    @ObservationIgnored private var removing = false
    @ObservationIgnored private var checkedForUpdate = false
    /// Position in `store.networkConnections` for each app + destination.
    @ObservationIgnored private var index: [String: Int] = [:]
    @ObservationIgnored private var appNames: [String: String] = [:]
    /// Called for every connection while clocked in: (app name, destination).
    @ObservationIgnored var onConnection: ((String, String) -> Void)?

    init(store: ActivityStore) {
        self.store = store
        super.init()
        refreshState()
    }

    // MARK: Collector

    func start() {
        tracking = true
        connect()
        // The extension may be installed or restarted mid-session; keep trying.
        retryTimer = Timer.repeating(every: 5) { [weak self] in
            guard let self, self.connection == nil else { return }
            self.connect()
        }
    }

    func stop() {
        tracking = false
        retryTimer?.invalidate()
        retryTimer = nil
        disconnect()
        refreshState()
    }

    // MARK: Install / remove

    /// Installs the extension (macOS asks the user to approve it), then turns the filter on.
    func install() {
        removing = false
        let request = OSSystemExtensionRequest.activationRequest(forExtensionWithIdentifier: NetworkIPC.extensionBundleID,
                                                                 queue: .main)
        request.delegate = self
        OSSystemExtensionManager.shared.submitRequest(request)
    }

    /// Turns the filter off and uninstalls the extension.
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
                self.state = manager.isEnabled ? .installed : .notInstalled
                // If the extension is in use, make sure the installed copy matches this build.
                if manager.isEnabled, !self.checkedForUpdate {
                    self.checkedForUpdate = true
                    self.install()
                }
            }
        }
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
                    self.state = .installed
                    if self.tracking { self.connect() }
                }
            }
        }
    }

    private func fail(_ error: Error) {
        DispatchQueue.main.async { self.state = .failed(error.localizedDescription) }
    }

    // MARK: OSSystemExtensionRequestDelegate

    func request(_ request: OSSystemExtensionRequest, actionForReplacingExtension existing: OSSystemExtensionProperties,
                 withExtension ext: OSSystemExtensionProperties) -> OSSystemExtensionRequest.ReplacementAction {
        // Only swap the installed extension when the bundled one is a different version.
        existing.bundleVersion == ext.bundleVersion && existing.bundleShortVersion == ext.bundleShortVersion ? .cancel : .replace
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
        // "Cancelled" is our own answer above: the installed version is already current.
        if (error as? OSSystemExtensionError)?.code == .requestCanceled { return refreshState() }
        state = .failed(error.localizedDescription)
    }

    // MARK: Link to the extension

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
                self.state = .receiving
            }
        }
    }

    private func disconnect() {
        let connection = self.connection
        self.connection = nil
        connection?.invalidate()
    }

    // MARK: NetworkExtensionClient (called by the extension, off the main thread)

    func newConnection(appID: String, appPath: String, pid: Int32, host: String, port: String, direction: String, transport: String) {
        DispatchQueue.main.async {
            guard self.tracking else { return }
            // The app is not sandboxed, so it can find programs the extension could not read.
            let path = appPath.isEmpty && pid > 0 ? AppIdentity.path(pid: pid) : appPath
            self.record(appID: appID, appPath: path, host: host, port: port, direction: direction, transport: transport)
        }
    }

    private func record(appID: String, appPath: String, host: String, port: String, direction: String, transport: String) {
        let now = Date()
        // Group by app name, so an app's helper processes count as the app.
        let name = appName(appID: appID, path: appPath)
        onConnection?(name, host)
        let key = [name, host, port, direction, transport].joined(separator: "|")
        if let position = index[key], store.networkConnections.indices.contains(position),
           store.networkConnections[position].appName == name, store.networkConnections[position].host == host {
            store.networkConnections[position].count += 1
            store.networkConnections[position].lastSeen = now
            return
        }
        // New destination today, or the store was cleared or reloaded: find it or add it.
        let today = Calendar.current.startOfDay(for: now)
        if let position = store.networkConnections.firstIndex(where: {
            $0.appName == name && $0.host == host && $0.port == port && $0.direction == direction
                && $0.transport == transport && $0.firstSeen >= today
        }) {
            store.networkConnections[position].count += 1
            store.networkConnections[position].lastSeen = now
            index[key] = position
            return
        }
        store.networkConnections.append(NetworkConnection(appID: appID, appName: name, host: host,
                                                          port: port, direction: direction, transport: transport,
                                                          count: 1, firstSeen: now, lastSeen: now))
        index[key] = store.networkConnections.count - 1
    }

    /// The app a connection belongs to, using the same naming rule as every other collector.
    private func appName(appID: String, path: String) -> String {
        AppIdentity.name(forPath: path) ?? appID
    }
}
