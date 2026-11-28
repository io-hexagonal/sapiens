// SPDX-License-Identifier: AGPL-3.0-only
import Darwin
import Foundation

/// Lists running processes, groups them into apps, and measures how much processor time
/// each app used since the previous sample. Only this user's processes are readable; system
/// processes owned by root are skipped.
final class ProcessSampler {
    private var appByPID: [pid_t: String] = [:]
    private var cpuTimeByPID: [pid_t: UInt64] = [:]
    private var lastSampleAt = DispatchTime.now().uptimeNanoseconds
    private(set) var bundledApps: Set<String> = []
    private var rootsByApp: [String: Set<String>] = [:]
    private var launcherByApp: [String: String] = [:]
    private var signatureByRoot: [String: Signature] = [:]
    /// Where apps are normally installed on a Mac.
    private static let usualPlaces = ["/Applications/", "/System/", "/Library/", "/usr/", "/opt/", "/bin/", "/sbin/"]
    private let timebase: mach_timebase_info_data_t = {
        var info = mach_timebase_info_data_t()
        mach_timebase_info(&info)
        return info
    }()

    func reset() {
        appByPID = [:]
        cpuTimeByPID = [:]
        rootsByApp = [:]
        launcherByApp = [:]
        lastSampleAt = DispatchTime.now().uptimeNanoseconds
    }

    /// Where an app comes from. The signature is read the first time it is asked for.
    func provenance(of app: String) -> Provenance {
        var result = Provenance()
        let roots = rootsByApp[app] ?? []
        result.hasNameTwin = roots.filter { $0.hasSuffix(".app") }.count > 1
        result.launcher = launcherByApp[app]
        guard let root = roots.sorted().first, !root.isEmpty else { return result }
        result.location = (root as NSString).abbreviatingWithTildeInPath
        result.isInUnusualPlace = !Self.usualPlaces.contains { root.hasPrefix($0) } && !root.contains("/Applications/")
        if signatureByRoot[root] == nil { signatureByRoot[root] = CodeSignature.read(root: root) }
        result.signature = signatureByRoot[root] ?? .unknown
        return result
    }

    /// The nearest ancestor that is a different app. Shells and other plain programs are passed through.
    private func launcher(of pid: pid_t, named name: String) -> String? {
        var current = pid
        for _ in 0..<6 {
            guard let parent = AppIdentity.parent(pid: current), parent > 1 else { return nil }
            let path = AppIdentity.path(pid: parent)
            if AppIdentity.isAppBundle(path: path), let parentName = AppIdentity.name(forPath: path), parentName != name {
                return parentName
            }
            current = parent
        }
        return nil
    }

    /// The app a process belongs to, if it is one we can read.
    func app(pid: pid_t) -> String? {
        if let known = appByPID[pid] { return known.isEmpty ? nil : known }
        let path = AppIdentity.path(pid: pid)
        let name = AppIdentity.name(forPath: path) ?? ""
        appByPID[pid] = name
        if !name.isEmpty, AppIdentity.isAppBundle(path: path) { bundledApps.insert(name) }
        if !name.isEmpty {
            rootsByApp[name, default: []].insert(AppIdentity.root(forPath: path))
            if launcherByApp[name] == nil { launcherByApp[name] = launcher(of: pid, named: name) }
        }
        return name.isEmpty ? nil : name
    }

    /// Processor use per app since the last call, as a percentage of one core.
    func cpuByApp() -> [String: Double] {
        var pids = [pid_t](repeating: 0, count: 8192)
        let found = Int(proc_listallpids(&pids, Int32(pids.count * MemoryLayout<pid_t>.size)))
        let now = DispatchTime.now().uptimeNanoseconds
        let elapsed = Double(max(now - lastSampleAt, 1))
        lastSampleAt = now

        var usage: [String: Double] = [:]
        var alive = Set<pid_t>()
        for pid in pids.prefix(max(0, min(found, pids.count))) where pid > 0 {
            alive.insert(pid)
            guard let app = app(pid: pid), let cpuTime = Self.cpuTime(pid: pid, timebase: timebase) else { continue }
            if let previous = cpuTimeByPID[pid], cpuTime >= previous {
                usage[app, default: 0] += Double(cpuTime - previous) / elapsed * 100
            }
            cpuTimeByPID[pid] = cpuTime
        }
        // Forget processes that have exited (their ids can be reused).
        appByPID = appByPID.filter { alive.contains($0.key) }
        cpuTimeByPID = cpuTimeByPID.filter { alive.contains($0.key) }
        return usage
    }

    /// Total processor time a process has used, in nanoseconds.
    private static func cpuTime(pid: pid_t, timebase: mach_timebase_info_data_t) -> UInt64? {
        var info = rusage_info_v2()
        let result = withUnsafeMutablePointer(to: &info) {
            $0.withMemoryRebound(to: rusage_info_t?.self, capacity: 1) { proc_pid_rusage(pid, RUSAGE_INFO_V2, $0) }
        }
        guard result == 0 else { return nil }
        // Reported in machine time units; convert to nanoseconds.
        return (info.ri_user_time + info.ri_system_time) * UInt64(timebase.numer) / UInt64(timebase.denom)
    }
}
