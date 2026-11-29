// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum AppReopening {
    private static let shell = URL(fileURLWithPath: "/bin/sh", isDirectory: false)
    private static let openOnceTheProcessHasQuit =
        "while /bin/kill -0 \"$1\" 2>/dev/null; do /bin/sleep 0.2; done; /usr/bin/open \"$2\""

    static func openOnceThisCopyHasQuit(_ app: URL) -> Bool {
        let waiting = Process()
        waiting.executableURL = shell
        waiting.arguments = ["-c", openOnceTheProcessHasQuit, "sh", String(ProcessInfo.processInfo.processIdentifier), app.path]
        do {
            try waiting.run()
            return true
        } catch {
            return false
        }
    }
}
