// SPDX-License-Identifier: AGPL-3.0-only
import Darwin

final class OriginsOfApps {
    private var rootsByApp: [String: Set<String>] = [:]
    private var launcherByApp: [String: String] = [:]
    private var signatureByRoot: [String: Signature] = [:]
    private var isSignedByAppleByRoot: [String: Bool] = [:]
    private var iconByRoot: [String: String?] = [:]

    func forgetEveryProgram() {
        rootsByApp = [:]
        launcherByApp = [:]
    }

    func remember(programAt path: String, of app: String, runningAs pid: pid_t) {
        rootsByApp[app, default: []].insert(AppIdentity.root(forPath: path))
        if launcherByApp[app] == nil {
            launcherByApp[app] = LauncherSearch.nearestAncestorThatIsAnotherApp(of: pid, named: app, parent: RunningProcesses.parent(pid:),
                                                                                       path: RunningProcesses.path(pid:))
        }
    }

    func origin(of app: String) -> Origin {
        OriginOfAnApp.from(roots: rootsByApp[app] ?? [], launcher: launcherByApp[app],
                           isWorkForTheAppsThatShowWebContent: app == AppIdentity.nameOfSharedWebKitHelpers,
                           readings: OriginOfAnApp.Readings(signature: signature(root:), isSignedByApple: isSignedByApple(root:),
                                                            icon: icon(ofBundleAt:)))
    }

    private func signature(root: String) -> Signature {
        if let known = signatureByRoot[root] { return known }
        let signature = CodeSignature.read(root: root)
        signatureByRoot[root] = signature
        return signature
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
}
