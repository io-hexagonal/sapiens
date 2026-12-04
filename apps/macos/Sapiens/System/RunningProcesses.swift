// SPDX-License-Identifier: AGPL-3.0-only
import Darwin

enum RunningProcesses {
    private static let mostProcessesListed = 8192
    private static let mostBytesInAProcessPath = 4 * Int(MAXPATHLEN)
    private static let mostBytesInANameInTheProcessTable = 4 * Int(MAXCOMLEN)

    static func processIDs() -> [pid_t] {
        var pids = [pid_t](repeating: 0, count: mostProcessesListed)
        let found = Int(proc_listallpids(&pids, Int32(pids.count * MemoryLayout<pid_t>.size)))
        return pids.prefix(max(0, min(found, pids.count))).filter { $0 > 0 }
    }

    static func path(pid: pid_t) -> String {
        var buffer = [CChar](repeating: 0, count: mostBytesInAProcessPath)
        return proc_pidpath(pid, &buffer, UInt32(buffer.count)) > 0 ? String(cString: buffer) : ""
    }

    static func nameInTheProcessTable(pid: pid_t) -> String? {
        var buffer = [CChar](repeating: 0, count: mostBytesInANameInTheProcessTable)
        return proc_name(pid, &buffer, UInt32(buffer.count)) > 0 ? String(cString: buffer) : nil
    }

    static func parent(pid: pid_t) -> pid_t? {
        var info = proc_bsdinfo()
        let size = Int32(MemoryLayout<proc_bsdinfo>.size)
        guard proc_pidinfo(pid, PROC_PIDTBSDINFO, 0, &info, size) == size else { return nil }
        return pid_t(info.pbi_ppid)
    }
}
