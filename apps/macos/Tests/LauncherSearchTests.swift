// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class LauncherSearchTests: XCTestCase {
    private struct Processes {
        var parentByPID: [pid_t: pid_t] = [:]
        var pathByPID: [pid_t: String] = [:]

        func launcher(of pid: pid_t, named name: String) -> String? {
            LauncherSearch.nearestAncestorThatIsAnotherApp(of: pid, named: name, parent: { parentByPID[$0] },
                                                                  path: { pathByPID[$0] ?? "" })
        }
    }

    private let terminal = "/System/Applications/Utilities/Terminal.app/Contents/MacOS/Terminal"
    private let shell = "/bin/zsh"
    private let tool = "/usr/local/bin/tool"
    private let editor = "/Applications/Editor.app/Contents/MacOS/Editor"
    private let helperOfTheEditor = "/Applications/Editor.app/Contents/Frameworks/Editor Helper.app/Contents/MacOS/Editor Helper"

    func testAnAppStartedThroughAShellIsLaunchedByTheAppTheShellRunsIn() {
        let processes = Processes(parentByPID: [300: 200, 200: 100, 100: 1], pathByPID: [300: tool, 200: shell, 100: terminal])
        XCTAssertEqual(processes.launcher(of: 300, named: "tool"), "Terminal")
    }

    func testAnAncestorOfTheSameAppIsNotItsLauncher() {
        let processes = Processes(parentByPID: [300: 200, 200: 100, 100: 1],
                                  pathByPID: [300: helperOfTheEditor, 200: editor, 100: terminal])
        XCTAssertEqual(processes.launcher(of: 300, named: "Editor"), "Terminal")
    }

    func testAnAppStartedByTheSystemsOwnLauncherHasNone() {
        let processes = Processes(parentByPID: [100: 1], pathByPID: [100: editor, 1: "/sbin/launchd"])
        XCTAssertNil(processes.launcher(of: 100, named: "Editor"))
    }

    func testAnAppStartedOnlyByProgramsOutsideAnyAppHasNone() {
        let processes = Processes(parentByPID: [300: 200, 200: 1], pathByPID: [300: tool, 200: shell])
        XCTAssertNil(processes.launcher(of: 300, named: "tool"))
    }

    func testAParentThatCannotBeReadLeavesTheLauncherNotKnown() {
        XCTAssertNil(Processes(parentByPID: [:], pathByPID: [300: tool]).launcher(of: 300, named: "tool"))
        let pathOfTheParentNotRead = Processes(parentByPID: [300: 200, 200: 100, 100: 1], pathByPID: [300: tool, 100: terminal])
        XCTAssertEqual(pathOfTheParentNotRead.launcher(of: 300, named: "tool"), "Terminal")
    }

    func testTheSearchReadsNoMoreAncestorsThanItsLimit() {
        let limit = pid_t(LauncherSearch.mostAncestorsSearchedForALauncher)
        func chain(shellsBetween count: pid_t) -> Processes {
            var processes = Processes()
            let pidOfTheTool = 1000 + count + 1
            processes.pathByPID[pidOfTheTool] = tool
            processes.pathByPID[1000] = terminal
            processes.parentByPID[1000] = 1
            for pid in (1000 + 1)...pidOfTheTool {
                processes.parentByPID[pid] = pid - 1
                if pid != pidOfTheTool { processes.pathByPID[pid] = shell }
            }
            return processes
        }
        XCTAssertEqual(chain(shellsBetween: limit - 1).launcher(of: 1000 + limit, named: "tool"), "Terminal")
        XCTAssertNil(chain(shellsBetween: limit).launcher(of: 1000 + limit + 1, named: "tool"))
    }
}
