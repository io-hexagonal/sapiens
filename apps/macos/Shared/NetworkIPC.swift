// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

/// Shared by the app and the network extension: how the two talk to each other.
/// The extension runs as a separate system process, so it reports connections to the app over XPC.
enum NetworkIPC {
    /// Bundle identifier of the system extension: the app's own, with this suffix (see project.yml).
    static let extensionBundleID: String = {
        let suffix = ".NetworkExtension"
        let own = Bundle.main.bundleIdentifier ?? ""
        return own.hasSuffix(suffix) ? own : own + suffix
    }()
    /// The name the extension listens on, read from the extension's own Info.plist
    /// (NEMachServiceName) so the app and the extension it bundles always agree.
    /// The name includes the extension's build version; see project.yml for why.
    static let machServiceName: String = {
        var info = Bundle.main.infoDictionary
        if Bundle.main.bundleIdentifier != extensionBundleID {
            // Running in the app: look inside the embedded extension.
            let plist = Bundle.main.bundleURL
                .appendingPathComponent("Contents/Library/SystemExtensions/\(extensionBundleID).systemextension/Contents/Info.plist")
            info = NSDictionary(contentsOf: plist) as? [String: Any]
        }
        let settings = info?["NetworkExtension"] as? [String: Any]
        return settings?["NEMachServiceName"] as? String ?? ""
    }()
}

/// Calls the app makes on the extension.
@objc protocol NetworkExtensionService {
    /// The app announces itself; after this the extension starts reporting connections.
    func register(_ completion: @escaping (Bool) -> Void)
}

/// Calls the extension makes on the app.
@objc protocol NetworkExtensionClient {
    /// One new connection. `appID` is the signing identifier and `appPath` the location of the app
    /// that owns it;
    /// either can be empty when the extension cannot read the program, so `pid` lets the app look it up.
    /// `direction` is "out" or "in"; `transport` is "TCP", "UDP" or a protocol number.
    func newConnection(appID: String, appPath: String, pid: Int32, host: String, port: String, direction: String, transport: String)
}
