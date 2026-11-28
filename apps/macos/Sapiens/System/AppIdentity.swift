// SPDX-License-Identifier: AGPL-3.0-only
import Darwin
import Foundation

/// One naming rule for "which app does this process belong to", used by every collector
/// so that windows, network, audio and processor evidence land on the same app.
enum AppIdentity {
    /// The outermost ".app" in the path, so helper processes count as their parent app.
    /// Programs outside any app bundle are named after their executable.
    static func name(forPath path: String) -> String? {
        guard !path.isEmpty else { return nil }
        let components = path.split(separator: "/").map(String.init)
        // Safari and other WebKit apps do their network and audio through shared system helpers.
        if path.contains("WebKit.framework") { return "Web content (Safari / WebKit)" }
        let name = components.first { $0.hasSuffix(".app") }.map { String($0.dropLast(4)) } ?? components.last
        // File names can spell the same letters in two ways (composed or not). Settle on one,
        // so that a name is the same text everywhere it is compared.
        return name?.precomposedStringWithCanonicalMapping
    }

    static func isAppBundle(path: String) -> Bool {
        path.contains(".app/")
    }

    static func path(pid: pid_t) -> String {
        var buffer = [CChar](repeating: 0, count: 4096)
        return proc_pidpath(pid, &buffer, UInt32(buffer.count)) > 0 ? String(cString: buffer) : ""
    }

    static func name(pid: pid_t) -> String? {
        name(forPath: path(pid: pid))
    }

    /// The app bundle a program lives in, or the program itself when it is not in one.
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
