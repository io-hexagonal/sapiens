// SPDX-License-Identifier: AGPL-3.0-only
import Foundation
import NetworkExtension
import Security

/// The content filter. macOS shows it every new network connection on the machine,
/// together with the app that owns it. It records and always allows: nothing is blocked,
/// and it never looks at the data inside a connection.
final class FilterDataProvider: NEFilterDataProvider {
    override func startFilter(completionHandler: @escaping (Error?) -> Void) {
        // Ask to see every connection, in both directions, on every protocol.
        let everything = NENetworkRule(remoteNetwork: nil, remotePrefix: 0, localNetwork: nil, localPrefix: 0,
                                       protocol: .any, direction: .any)
        let settings = NEFilterSettings(rules: [NEFilterRule(networkRule: everything, action: .filterData)],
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
        // Prefer the name the app asked for; fall back to the IP address.
        let host = flow.remoteHostname ?? endpoint?.hostname ?? ""
        let transport: String
        switch flow.socketProtocol {
        case IPPROTO_TCP: transport = "TCP"
        case IPPROTO_UDP: transport = "UDP"
        default: transport = "\(flow.socketProtocol)"
        }
        let app = sourceApp(flow.sourceAppAuditToken)
        AppLink.shared.send(appID: app.id,
                            appPath: app.path,
                            pid: app.pid,
                            host: host,
                            port: endpoint?.port ?? "",
                            direction: flow.direction == .inbound ? "in" : "out",
                            transport: transport)
    }

    // MARK: Which app owns the connection

    private var appCache: [Data: (id: String, path: String, pid: Int32)] = [:]
    private let cacheLock = NSLock()

    /// Looks up the signing identifier, location and process id of the app behind a connection.
    /// The extension is sandboxed and cannot read programs installed outside /Applications and
    /// the system folders, so the identifier and path can come back empty; the process id always works.
    private func sourceApp(_ auditToken: Data?) -> (id: String, path: String, pid: Int32) {
        guard let auditToken, auditToken.count >= MemoryLayout<audit_token_t>.size else { return ("unknown", "", 0) }
        cacheLock.lock()
        defer { cacheLock.unlock() }
        if let cached = appCache[auditToken] { return cached }

        // The process id is the sixth field of the audit token.
        let pid = Int32(bitPattern: auditToken.withUnsafeBytes { $0.loadUnaligned(as: audit_token_t.self) }.val.5)
        var result = (id: "unknown", path: "", pid: pid)
        var code: SecCode?
        var staticCode: SecStaticCode?
        let attributes = [kSecGuestAttributeAudit: auditToken] as CFDictionary
        if SecCodeCopyGuestWithAttributes(nil, attributes, [], &code) == errSecSuccess, let code,
           SecCodeCopyStaticCode(code, [], &staticCode) == errSecSuccess, let staticCode {
            var info: CFDictionary?
            if SecCodeCopySigningInformation(staticCode, [], &info) == errSecSuccess,
               let identifier = (info as? [String: Any])?[kSecCodeInfoIdentifier as String] as? String {
                result.id = identifier
            }
            var url: CFURL?
            if SecCodeCopyPath(staticCode, [], &url) == errSecSuccess, let url {
                result.path = (url as URL).path
            }
        }
        if result.path.isEmpty {
            var buffer = [CChar](repeating: 0, count: 4096)
            if proc_pidpath(pid, &buffer, UInt32(buffer.count)) > 0 { result.path = String(cString: buffer) }
        }
        if appCache.count > 500 { appCache.removeAll() }
        appCache[auditToken] = result
        return result
    }
}
