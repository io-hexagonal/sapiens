// SPDX-License-Identifier: AGPL-3.0-only
import Foundation
import Security

final class AppLink: NSObject, NSXPCListenerDelegate, NetworkExtensionService {
    static let shared = AppLink()

    private var listener: NSXPCListener?
    private var connectionToRegisteredApp: NSXPCConnection?
    private let lock = NSLock()

    func start() {
        let listener = NSXPCListener(machServiceName: NetworkIPC.machServiceName)
        listener.delegate = self
        listener.resume()
        self.listener = listener
    }

    func listener(_ listener: NSXPCListener, shouldAcceptNewConnection newConnection: NSXPCConnection) -> Bool {
        guard let requirement = Self.signingRequirementOfTheSapiensApp else {
            NSLog("Sapiens: refused a connection because the extension could not read its own signing team")
            return false
        }
        newConnection.setCodeSigningRequirement(requirement)
        newConnection.exportedInterface = NSXPCInterface(with: NetworkExtensionService.self)
        newConnection.exportedObject = self
        newConnection.remoteObjectInterface = NSXPCInterface(with: NetworkExtensionClient.self)
        let forgetIfRegistered: () -> Void = { [weak self, weak newConnection] in
            guard let self else { return }
            self.lock.lock()
            if self.connectionToRegisteredApp === newConnection { self.connectionToRegisteredApp = nil }
            self.lock.unlock()
        }
        newConnection.invalidationHandler = forgetIfRegistered
        newConnection.interruptionHandler = forgetIfRegistered
        newConnection.resume()
        return true
    }

    func register(_ completion: @escaping (Bool) -> Void) {
        lock.lock()
        connectionToRegisteredApp = NSXPCConnection.current()
        lock.unlock()
        completion(true)
    }

    func send(appID: String, appPath: String, pid: Int32, host: String, port: String, direction: String, transport: String) {
        lock.lock()
        let connection = connectionToRegisteredApp
        lock.unlock()
        guard let client = connection?.remoteObjectProxyWithErrorHandler({ _ in }) as? NetworkExtensionClient else { return }
        client.newConnection(appID: appID, appPath: appPath, pid: pid, host: host, port: port, direction: direction, transport: transport)
    }
}

private extension AppLink {
    static let signingRequirementOfTheSapiensApp: String? = {
        guard let team = teamThatSignedThisExtension, isSafeInsideARequirementString(team),
              isSafeInsideARequirementString(NetworkIPC.appBundleID) else { return nil }
        return "anchor apple generic and identifier \"\(NetworkIPC.appBundleID)\" and certificate leaf[subject.OU] = \"\(team)\""
    }()

    static var teamThatSignedThisExtension: String? {
        var runningCode: SecCode?
        var codeOnDisk: SecStaticCode?
        var signingInformation: CFDictionary?
        guard SecCodeCopySelf([], &runningCode) == errSecSuccess, let runningCode,
              SecCodeCopyStaticCode(runningCode, [], &codeOnDisk) == errSecSuccess, let codeOnDisk,
              SecCodeCopySigningInformation(codeOnDisk, SecCSFlags(rawValue: kSecCSSigningInformation),
                                            &signingInformation) == errSecSuccess,
              let team = (signingInformation as? [String: Any])?[kSecCodeInfoTeamIdentifier as String] as? String,
              !team.isEmpty else { return nil }
        return team
    }

    static func isSafeInsideARequirementString(_ value: String) -> Bool {
        !value.isEmpty && value.allSatisfy { $0.isASCII && ($0.isLetter || $0.isNumber || $0 == "." || $0 == "-") }
    }
}
