// SPDX-License-Identifier: AGPL-3.0-only
import Darwin
import Foundation

final class ProcessSampler {
    private static let foldersWhereAppsAreNormallyInstalled = ["/Applications/", "/System/", "/Library/", "/usr/", "/opt/", "/bin/", "/sbin/"]
    private static let mostAncestorsSearchedForALauncher = 6
    private static let mostProcessesListed = 8192

    private var appByPID: [pid_t: String] = [:]
    private var cpuNanosecondsByPID: [pid_t: UInt64] = [:]
    private var lastSampleAt = DispatchTime.now().uptimeNanoseconds
    private var rootsByApp: [String: Set<String>] = [:]
    private var launcherByApp: [String: String] = [:]
    private var signatureByRoot: [String: Signature] = [:]
    private var isSignedByAppleByRoot: [String: Bool] = [:]
    private var iconByRoot: [String: String?] = [:]
    private let timebase: mach_timebase_info_data_t = {
        var info = mach_timebase_info_data_t()
        mach_timebase_info(&info)
        return info
    }()

    func reset() {
        appByPID = [:]
        cpuNanosecondsByPID = [:]
        rootsByApp = [:]
        launcherByApp = [:]
        lastSampleAt = DispatchTime.now().uptimeNanoseconds
    }

    func origin(of app: String) -> Origin {
        var result = Origin()
        let roots = rootsByApp[app] ?? []
        result.hasNameTwin = roots.filter { $0.hasSuffix(".app") }.count > 1
        result.launcher = launcherByApp[app]
        let isWorkForTheAppsThatShowWebContent = app == AppIdentity.nameOfSharedWebKitHelpers
        result.isPartOfTheOperatingSystem = !isWorkForTheAppsThatShowWebContent
            && OperatingSystemPart.isAmong(roots: roots, isSignedByApple: isSignedByApple(root:))
        guard let root = roots.sorted().first, !root.isEmpty else { return result }
        result.location = (root as NSString).abbreviatingWithTildeInPath
        result.isInUnusualPlace = !Self.foldersWhereAppsAreNormallyInstalled.contains { root.hasPrefix($0) }
            && !root.contains("/Applications/")
        if signatureByRoot[root] == nil { signatureByRoot[root] = CodeSignature.read(root: root) }
        result.signature = signatureByRoot[root] ?? .unknown
        result.icon = isWorkForTheAppsThatShowWebContent ? nil : icon(ofBundleAt: root)
        return result
    }

    private func icon(ofBundleAt root: String) -> String? {
        if let known = iconByRoot[root] { return known }
        let icon = AppIcon.pngDataURL(ofBundleAt: root)
        iconByRoot[root] = .some(icon)
        return icon
    }

    private func isSignedByApple(root: String) -> Bool {
        if let known = isSignedByAppleByRoot[root] { return known }
        let isSigned = CodeSignature.isSignedByApple(root: root)
        isSignedByAppleByRoot[root] = isSigned
        return isSigned
    }

    private func nearestAncestorThatIsAnotherApp(of pid: pid_t, named name: String) -> String? {
        var current = pid
        for _ in 0..<Self.mostAncestorsSearchedForALauncher {
            guard let parent = AppIdentity.parent(pid: current), parent > 1 else { return nil }
            let path = AppIdentity.path(pid: parent)
            if AppIdentity.isAppBundle(path: path), let parentName = AppIdentity.name(forPath: path), parentName != name {
                return parentName
            }
            current = parent
        }
        return nil
    }

    func app(pid: pid_t) -> String? {
        if let known = appByPID[pid] { return known.isEmpty ? nil : known }
        let path = AppIdentity.path(pid: pid)
        let name = AppIdentity.name(forPath: path) ?? ""
        appByPID[pid] = name
        if !name.isEmpty {
            rootsByApp[name, default: []].insert(AppIdentity.root(forPath: path))
            if launcherByApp[name] == nil { launcherByApp[name] = nearestAncestorThatIsAnotherApp(of: pid, named: name) }
        }
        return name.isEmpty ? nil : name
    }

    func cpuPercentOfOneCoreByAppSinceLastCall() -> [String: Double] {
        var pids = [pid_t](repeating: 0, count: Self.mostProcessesListed)
        let found = Int(proc_listallpids(&pids, Int32(pids.count * MemoryLayout<pid_t>.size)))
        let now = DispatchTime.now().uptimeNanoseconds
        let elapsedNanoseconds = Double(max(now - lastSampleAt, 1))
        lastSampleAt = now

        var percentByApp: [String: Double] = [:]
        var alive = Set<pid_t>()
        for pid in pids.prefix(max(0, min(found, pids.count))) where pid > 0 {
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
