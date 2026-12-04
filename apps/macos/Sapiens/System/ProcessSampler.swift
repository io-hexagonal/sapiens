// SPDX-License-Identifier: AGPL-3.0-only
import Darwin
import Foundation

final class ProcessSampler {
    private var appByPID: [pid_t: String] = [:]
    private var cpuNanosecondsByPID: [pid_t: UInt64] = [:]
    private var lastSampleAt = DispatchTime.now().uptimeNanoseconds
    private let origins = OriginsOfApps()
    private let timebase: mach_timebase_info_data_t = {
        var info = mach_timebase_info_data_t()
        mach_timebase_info(&info)
        return info
    }()

    func reset() {
        appByPID = [:]
        cpuNanosecondsByPID = [:]
        origins.forgetEveryProgram()
        lastSampleAt = DispatchTime.now().uptimeNanoseconds
    }

    func origin(of app: String) -> Origin {
        origins.origin(of: app)
    }

    func app(pid: pid_t) -> String? {
        if let known = appByPID[pid] { return known.isEmpty ? nil : known }
        let path = RunningProcesses.path(pid: pid)
        let name = AppIdentity.name(ofProgramAt: path, namedInTheProcessTable: RunningProcesses.nameInTheProcessTable(pid: pid)) ?? ""
        appByPID[pid] = name
        if !path.isEmpty, !name.isEmpty { origins.remember(programAt: path, of: name, runningAs: pid) }
        return name.isEmpty ? nil : name
    }

    func cpuPercentOfOneCoreByAppSinceLastCall() -> [String: Double] {
        let now = DispatchTime.now().uptimeNanoseconds
        let elapsedNanoseconds = Double(max(now - lastSampleAt, 1))
        lastSampleAt = now

        var percentByApp: [String: Double] = [:]
        var alive = Set<pid_t>()
        for pid in RunningProcesses.processIDs() {
            alive.insert(pid)
            guard let app = app(pid: pid), let cpuNanoseconds = cpuNanoseconds(pid: pid) else { continue }
            if let previous = cpuNanosecondsByPID[pid], cpuNanoseconds >= previous {
                percentByApp[app, default: 0] += Double(cpuNanoseconds - previous) / elapsedNanoseconds * 100
            }
            cpuNanosecondsByPID[pid] = cpuNanoseconds
        }
        forgetExitedProcessesWhoseIDsCanBeReused(alive: alive)
        return percentByApp
    }

    private func forgetExitedProcessesWhoseIDsCanBeReused(alive: Set<pid_t>) {
        appByPID = appByPID.filter { alive.contains($0.key) }
        cpuNanosecondsByPID = cpuNanosecondsByPID.filter { alive.contains($0.key) }
    }

    private func cpuNanoseconds(pid: pid_t) -> UInt64? {
        var info = rusage_info_v2()
        let result = withUnsafeMutablePointer(to: &info) {
            $0.withMemoryRebound(to: rusage_info_t?.self, capacity: 1) { proc_pid_rusage(pid, RUSAGE_INFO_V2, $0) }
        }
        guard result == 0 else { return nil }
        return nanoseconds(fromMachTime: info.ri_user_time + info.ri_system_time)
    }

    private func nanoseconds(fromMachTime machTime: UInt64) -> UInt64 {
        machTime * UInt64(timebase.numer) / UInt64(timebase.denom)
    }
}
