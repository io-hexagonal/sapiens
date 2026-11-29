// SPDX-License-Identifier: AGPL-3.0-only
import Foundation
import NetworkExtension
import Security

final class FilterDataProvider: NEFilterDataProvider {
    private let owners = ConnectionOwnerLookup()

    override func startFilter(completionHandler: @escaping (Error?) -> Void) {
        let everyConnectionInBothDirections = NENetworkRule(remoteNetwork: nil, remotePrefix: 0, localNetwork: nil,
                                                            localPrefix: 0, protocol: .any, direction: .any)
        let settings = NEFilterSettings(rules: [NEFilterRule(networkRule: everyConnectionInBothDirections, action: .filterData)],
                                        defaultAction: .allow)
        apply(settings, completionHandler: completionHandler)
    }

    override func stopFilter(with reason: NEProviderStopReason, completionHandler: @escaping () -> Void) {
        completionHandler()
    }

    override func handleNewFlow(_ flow: NEFilterFlow) -> NEFilterNewFlowVerdict {
        if let socketFlow = flow as? NEFilterSocketFlow {
            report(socketFlow)
        }
        return .allow()
    }

    private func report(_ flow: NEFilterSocketFlow) {
        let endpoint = flow.remoteEndpoint as? NWHostEndpoint
        let nameTheAppAskedFor = flow.remoteHostname
        let ipAddress = endpoint?.hostname
        let direction: ConnectionDirection = flow.direction == .inbound ? .incoming : .outgoing
        let owner = owners.owner(of: flow.sourceAppAuditToken)
        AppLink.shared.send(appID: owner.signingID,
                            appPath: owner.path,
                            pid: owner.pid,
                            host: nameTheAppAskedFor ?? ipAddress ?? "",
                            port: endpoint?.port ?? "",
                            direction: direction.rawValue,
                            transport: ConnectionTransport.name(ofSocketProtocol: flow.socketProtocol))
    }
}

private struct ConnectionOwner {
    static let signingIDWhenUnreadableFromTheSandbox = "unknown"
    static let pathWhenUnreadableFromTheSandbox = ""
    static let unidentified = ConnectionOwner(pid: 0)

    var signingID = signingIDWhenUnreadableFromTheSandbox
    var path = pathWhenUnreadableFromTheSandbox
    let pid: Int32
}

private final class ConnectionOwnerLookup {
    private static let mostOwnersKept = 500
    private static let mostBytesInAProcessPath = 4 * Int(MAXPATHLEN)

    private var ownerByAuditToken: [Data: ConnectionOwner] = [:]
    private let lock = NSLock()

    func owner(of auditToken: Data?) -> ConnectionOwner {
        guard let auditToken, auditToken.count >= MemoryLayout<audit_token_t>.size else { return .unidentified }
        lock.lock()
        defer { lock.unlock() }
        if let cached = ownerByAuditToken[auditToken] { return cached }

        var owner = ConnectionOwner(pid: Self.processID(in: auditToken))
        if let code = Self.codeOnDisk(of: auditToken) {
            if let signingID = Self.signingID(of: code) { owner.signingID = signingID }
            if let path = Self.path(of: code) { owner.path = path }
        }
        if owner.path.isEmpty, let path = Self.pathFromTheProcessTable(pid: owner.pid) { owner.path = path }

        if ownerByAuditToken.count > Self.mostOwnersKept { ownerByAuditToken.removeAll() }
        ownerByAuditToken[auditToken] = owner
        return owner
    }

    private static func processID(in auditToken: Data) -> Int32 {
        let token = auditToken.withUnsafeBytes { $0.loadUnaligned(as: audit_token_t.self) }
        let processIDField = token.val.5
        return Int32(bitPattern: processIDField)
    }

    private static func codeOnDisk(of auditToken: Data) -> SecStaticCode? {
        var runningCode: SecCode?
        var codeOnDisk: SecStaticCode?
        let attributes = [kSecGuestAttributeAudit: auditToken] as CFDictionary
        guard SecCodeCopyGuestWithAttributes(nil, attributes, [], &runningCode) == errSecSuccess, let runningCode,
              SecCodeCopyStaticCode(runningCode, [], &codeOnDisk) == errSecSuccess else { return nil }
        return codeOnDisk
    }

    private static func signingID(of code: SecStaticCode) -> String? {
        var information: CFDictionary?
        guard SecCodeCopySigningInformation(code, [], &information) == errSecSuccess else { return nil }
        return (information as? [String: Any])?[kSecCodeInfoIdentifier as String] as? String
    }

    private static func path(of code: SecStaticCode) -> String? {
        var url: CFURL?
        guard SecCodeCopyPath(code, [], &url) == errSecSuccess, let url else { return nil }
        return (url as URL).path
    }

    private static func pathFromTheProcessTable(pid: Int32) -> String? {
        var buffer = [CChar](repeating: 0, count: mostBytesInAProcessPath)
        return proc_pidpath(pid, &buffer, UInt32(buffer.count)) > 0 ? String(cString: buffer) : nil
    }
}
