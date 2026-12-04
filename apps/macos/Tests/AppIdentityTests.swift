// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class AppIdentityTests: XCTestCase {
    private let editor = "/Applications/Editor.app/Contents/MacOS/Editor"
    private let helperOfTheEditor = "/Applications/Editor.app/Contents/Frameworks/Editor Helper.app/Contents/MacOS/Editor Helper"
    private let pidOfNoProcess = pid_t.max

    func testAProgramIsNamedAfterTheOutermostAppBundleItIsIn() {
        XCTAssertEqual(AppIdentity.name(forPath: editor), "Editor")
        XCTAssertEqual(AppIdentity.name(forPath: helperOfTheEditor), "Editor")
        XCTAssertEqual(AppIdentity.name(forPath: "/Applications/Editor.app"), "Editor")
    }

    func testTheRootOfAProgramIsTheOutermostAppBundleItIsIn() {
        XCTAssertEqual(AppIdentity.root(forPath: helperOfTheEditor), "/Applications/Editor.app")
        XCTAssertEqual(AppIdentity.root(forPath: "/usr/local/bin/tool"), "/usr/local/bin/tool")
        XCTAssertEqual(AppIdentity.root(forPath: "/Applications/Editor.app"), "/Applications/Editor.app")
    }

    func testAProgramIsInsideAnAppBundleWhenItsRootIsOne() {
        XCTAssertTrue(AppIdentity.isInsideAnAppBundle(path: editor))
        XCTAssertFalse(AppIdentity.isInsideAnAppBundle(path: "/usr/local/bin/tool"))
        XCTAssertFalse(AppIdentity.isInsideAnAppBundle(path: "/Applications/Editor.app"))
        XCTAssertTrue(AppIdentity.isRootOfAnAppBundle(AppIdentity.root(forPath: editor)))
    }

    func testAProcessWhosePathCannotBeReadIsNamedByTheSameRuleFromTheProcessTable() {
        let nameInTheProcessTable = AppIdentity.name(forPath: ProcessInfo.processInfo.processName)
        XCTAssertNotNil(nameInTheProcessTable)
        XCTAssertEqual(AppIdentity.name(ofProgramAt: "", namedInTheProcessTable: RunningProcesses.nameInTheProcessTable(pid: getpid())),
                       nameInTheProcessTable)
        XCTAssertEqual(AppIdentity.name(ofProgramAt: editor, namedInTheProcessTable: "Other"), "Editor", "the path, when there is one, names the app")
    }

    func testAProcessTheSystemSaysNothingOfHasNoName() {
        XCTAssertNil(RunningProcesses.nameInTheProcessTable(pid: pidOfNoProcess))
        XCTAssertEqual(RunningProcesses.path(pid: pidOfNoProcess), "")
        XCTAssertNil(AppIdentity.name(ofProgramAt: "", namedInTheProcessTable: nil))
    }
}
