// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum ProgramName {
    private static let foldersThatNameNoProgram: Set<String> = [
        "versions", "version", "current", "latest", "releases", "release", "builds", "build", "dist", "bin", "sbin", "libexec",
        "lib", "local", "share", "usr", "opt", "contents", "macos", "resources", "helpers", "xpcservices",
    ]
    private static let bundleExtensions: Set<String> = ["xpc", "appex", "bundle", "plugin", "systemextension"]
    private static let fewestPartsOfAReverseDNSName = 3

    static func outsideAnAppBundle(path: String, nameGivenByBundle: (String) -> String?) -> String? {
        let components = path.split(separator: "/").map(String.init)
        guard let executable = components.last else { return nil }
        let folders = components.dropLast()
        if isVersionNumber(executable) {
            return folders.reversed().lazy.compactMap(nameOfFolder).first ?? executable
        }
        if isReverseDNS(executable), let bundle = folders.lastIndex(where: isBundle) {
            let bundlePath = "/" + components[...bundle].joined(separator: "/")
            if let given = nameGivenByBundle(bundlePath), !given.isEmpty, !isReverseDNS(given) { return given }
        }
        return executable
    }

    static func isVersionNumber(_ name: String) -> Bool {
        name.contains(where: \.isNumber) && name.allSatisfy { $0.isASCII && ($0.isNumber || $0 == ".") }
    }

    static func isReverseDNS(_ name: String) -> Bool {
        let parts = name.split(separator: ".", omittingEmptySubsequences: false)
        guard parts.count >= fewestPartsOfAReverseDNSName, parts.allSatisfy({ !$0.isEmpty }), let domain = parts.first else { return false }
        return domain.allSatisfy { $0.isASCII && $0.isLowercase }
    }

    private static func nameOfFolder(_ folder: String) -> String? {
        let name = String(folder.drop { $0 == "." })
        guard !name.isEmpty, !isVersionNumber(name), !foldersThatNameNoProgram.contains(name.lowercased()), !isBundle(name) else { return nil }
        return name
    }

    private static func isBundle(_ folder: String) -> Bool {
        bundleExtensions.contains((folder as NSString).pathExtension.lowercased())
    }
}
