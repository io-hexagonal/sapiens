// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

/// The extension's end of the connection to the app.
/// Connections are only reported while the app is connected (it connects on clock-in
/// and disconnects on clock-out); otherwise they are dropped, not stored.
/// Prototype: any local process could connect to this service. Check the caller's
/// code signature before shipping.
final class AppLink: NSObject, NSXPCListenerDelegate, NetworkExtensionService {
    static let shared = AppLink()

    private var listener: NSXPCListener?
    private var connection: NSXPCConnection?
    private let lock = NSLock()

    func start() {
        let listener = NSXPCListener(machServiceName: NetworkIPC.machServiceName)
        listener.delegate = self
        listener.resume()
        self.listener = listener
    }

    func listener(_ listener: NSXPCListener, shouldAcceptNewConnection newConnection: NSXPCConnection) -> Bool {
        newConnection.exportedInterface = NSXPCInterface(with: NetworkExtensionService.self)
        newConnection.exportedObject = self
        newConnection.remoteObjectInterface = NSXPCInterface(with: NetworkExtensionClient.self)
        let drop: () -> Void = { [weak self, weak newConnection] in
            guard let self else { return }
            self.lock.lock()
            if self.connection === newConnection { self.connection = nil }
            self.lock.unlock()
        }
        newConnection.invalidationHandler = drop
        newConnection.interruptionHandler = drop
        newConnection.resume()
        return true
    }

    // Called by the app. Reporting starts once it has registered.
    func register(_ completion: @escaping (Bool) -> Void) {
        lock.lock()
        connection = NSXPCConnection.current()
        lock.unlock()
        completion(true)
    }

    func send(appID: String, appPath: String, pid: Int32, host: String, port: String, direction: String, transport: String) {
        lock.lock()
        let connection = self.connection
        lock.unlock()
        guard let client = connection?.remoteObjectProxyWithErrorHandler({ _ in }) as? NetworkExtensionClient else { return }
        client.newConnection(appID: appID, appPath: appPath, pid: pid, host: host, port: port, direction: direction, transport: transport)
    }
}
