// SPDX-License-Identifier: AGPL-3.0-only
import Darwin

enum LauncherSearch {
    static let mostAncestorsSearchedForALauncher = 6
    private static let pidOfLaunchd: pid_t = 1

    static func nearestAncestorThatIsAnotherApp(of pid: pid_t, named name: String, parent: (pid_t) -> pid_t?,
                                                       path: (pid_t) -> String) -> String? {
        var current = pid
        for _ in 0..<mostAncestorsSearchedForALauncher {
            guard let ancestor = parent(current), ancestor > pidOfLaunchd else { return nil }
            let pathOfTheAncestor = path(ancestor)
            if AppIdentity.isInsideAnAppBundle(path: pathOfTheAncestor), let nameOfTheAncestor = AppIdentity.name(forPath: pathOfTheAncestor),
               nameOfTheAncestor != name {
                return nameOfTheAncestor
            }
            current = ancestor
        }
        return nil
    }
}
