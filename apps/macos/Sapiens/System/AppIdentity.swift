// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum AppIdentity {
    static let nameOfSharedWebKitHelpers = "Web content (Safari / WebKit)"
    private static let suffixOfAnAppBundle = ".app"

    static func name(forPath path: String) -> String? {
        guard !path.isEmpty else { return nil }
        if isSharedWebKitHelper(path: path) { return nameOfSharedWebKitHelpers }
        let components = path.split(separator: "/").map(String.init)
        let outermostAppBundle = components.first(where: isRootOfAnAppBundle).map { String($0.dropLast(suffixOfAnAppBundle.count)) }
        let name = outermostAppBundle ?? ProgramName.outsideAnAppBundle(path: path, nameGivenByBundle: nameGivenByBundle(at:))
        return name.map(spelledInOneUnicodeForm)
    }

    static func name(ofProgramAt path: String, namedInTheProcessTable nameInTheProcessTable: @autoclosure () -> String?) -> String? {
        name(forPath: path) ?? nameInTheProcessTable().flatMap(name(forPath:))
    }

    private static func nameGivenByBundle(at path: String) -> String? {
        let info = Bundle(path: path)?.infoDictionary
        return info?["CFBundleDisplayName"] as? String ?? info?["CFBundleName"] as? String
    }

    private static func isSharedWebKitHelper(path: String) -> Bool {
        path.contains("WebKit.framework")
    }

    private static func spelledInOneUnicodeForm(_ name: String) -> String {
        name.precomposedStringWithCanonicalMapping
    }

    static func isRootOfAnAppBundle(_ path: String) -> Bool {
        path.hasSuffix(suffixOfAnAppBundle)
    }

    static func isInsideAnAppBundle(path: String) -> Bool {
        root(forPath: path) != path
    }

    static func root(forPath path: String) -> String {
        let components = path.split(separator: "/", omittingEmptySubsequences: false).map(String.init)
        guard let outermostAppBundle = components.dropLast().firstIndex(where: isRootOfAnAppBundle) else { return path }
        return components[...outermostAppBundle].joined(separator: "/")
    }
}
