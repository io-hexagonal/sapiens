// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum NetworkIPC {
    private static let extensionSuffix = ".NetworkExtension"

    static let extensionBundleID: String = {
        let own = Bundle.main.bundleIdentifier ?? ""
        return own.hasSuffix(extensionSuffix) ? own : own + extensionSuffix
    }()

    static let appBundleID = String(extensionBundleID.dropLast(extensionSuffix.count))

    static let machServiceName: String = {
        let settings = extensionInfoDictionary?["NetworkExtension"] as? [String: Any]
        return settings?["NEMachServiceName"] as? String ?? ""
    }()

    private static var isRunningInsideTheExtension: Bool {
        Bundle.main.bundleIdentifier == extensionBundleID
    }

    private static var extensionInfoDictionary: [String: Any]? {
        if isRunningInsideTheExtension { return Bundle.main.infoDictionary }
        let infoPlistOfTheEmbeddedExtension = Bundle.main.bundleURL
            .appendingPathComponent("Contents/Library/SystemExtensions/\(extensionBundleID).systemextension/Contents/Info.plist")
        return NSDictionary(contentsOf: infoPlistOfTheEmbeddedExtension) as? [String: Any]
    }
}

enum ConnectionDirection: String {
    case incoming = "in"
    case outgoing = "out"
}

enum ConnectionTransport {
    static let tcp = "TCP"
    static let udp = "UDP"

    static func name(ofSocketProtocol socketProtocol: Int32) -> String {
        switch socketProtocol {
        case IPPROTO_TCP: tcp
        case IPPROTO_UDP: udp
        default: "\(socketProtocol)"
        }
    }
}

@objc protocol NetworkExtensionService {
    func register(_ completion: @escaping (Bool) -> Void)
}

@objc protocol NetworkExtensionClient {
    func newConnection(appID: String, appPath: String, pid: Int32, host: String, port: String, direction: String, transport: String)
}
