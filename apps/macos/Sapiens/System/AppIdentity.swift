// SPDX-License-Identifier: AGPL-3.0-only
import Darwin
import Foundation

enum AppIdentity {
    static let nameOfSharedWebKitHelpers = "Web content (Safari / WebKit)"
    private static let mostBytesInAProcessPath = 4 * Int(MAXPATHLEN)

    static func name(forPath path: String) -> String? {
        guard !path.isEmpty else { return nil }
        if isSharedWebKitHelper(path: path) { return nameOfSharedWebKitHelpers }
        let components = path.split(separator: "/").map(String.init)
        let outermostAppBundle = components.first { $0.hasSuffix(".app") }.map { String($0.dropLast(4)) }
        let name = outermostAppBundle ?? ProgramName.outsideAnAppBundle(path: path, nameGivenByBundle: nameGivenByBundle(at:))
        return name.map(spelledInOneUnicodeForm)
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

    static func isAppBundle(path: String) -> Bool {
        path.contains(".app/")
    }

    static func path(pid: pid_t) -> String {
        var buffer = [CChar](repeating: 0, count: mostBytesInAProcessPath)
        return proc_pidpath(pid, &buffer, UInt32(buffer.count)) > 0 ? String(cString: buffer) : ""
    }

    static func name(pid: pid_t) -> String? {
        name(forPath: path(pid: pid))
    }

    static func root(forPath path: String) -> String {
        guard let range = path.range(of: ".app/") else { return path }
        return String(path[..<range.lowerBound]) + ".app"
    }

    static func parent(pid: pid_t) -> pid_t? {
        var info = proc_bsdinfo()
        let size = Int32(MemoryLayout<proc_bsdinfo>.size)
        guard proc_pidinfo(pid, PROC_PIDTBSDINFO, 0, &info, size) == size else { return nil }
        return pid_t(info.pbi_ppid)
    }
}
