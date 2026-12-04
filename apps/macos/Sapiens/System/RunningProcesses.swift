// SPDX-License-Identifier: AGPL-3.0-only
import Darwin

enum RunningProcesses {
    private static let mostProcessesListed = 8192

    static func processIDs() -> [pid_t] {
        var pids = [pid_t](repeating: 0, count: mostProcessesListed)
        let found = Int(proc_listallpids(&pids, Int32(pids.count * MemoryLayout<pid_t>.size)))
        return pids.prefix(max(0, min(found, pids.count))).filter { $0 > 0 }
    }
}
