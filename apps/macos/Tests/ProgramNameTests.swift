// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class ProgramNameTests: XCTestCase {
    private let gpuTask = "/System/Library/Frameworks/ParavirtualizedGraphics.framework/Versions/A/XPCServices/"
        + "com.apple.gpusw.ParavirtualizedGraphicsGPUTask.xpc/Contents/MacOS/com.apple.gpusw.ParavirtualizedGraphicsGPUTask"
    private let gpuTaskBundle = "/System/Library/Frameworks/ParavirtualizedGraphics.framework/Versions/A/XPCServices/"
        + "com.apple.gpusw.ParavirtualizedGraphicsGPUTask.xpc"

    private func name(_ path: String, bundles: [String: String] = [:]) -> String? {
        ProgramName.outsideAnAppBundle(path: path) { bundles[$0] }
    }

    func testAProgramIsNamedAfterItsExecutable() {
        XCTAssertEqual(name("/usr/local/bin/node"), "node")
        XCTAssertEqual(name("/opt/homebrew/Cellar/ollama/0.5.1/bin/ollama"), "ollama")
        XCTAssertNil(name(""))
    }

    func testAnExecutableNamedOnlyByItsVersionIsNamedAfterTheFolderOfTheTool() {
        XCTAssertEqual(name("/Users/dana/.local/share/claude/versions/2.1.332"), "claude")
        XCTAssertEqual(name("/Users/dana/tools/agent/releases/1.4/bin/1.4.0"), "agent")
        XCTAssertEqual(name("/Users/dana/.helper/12.0.1"), "helper")
    }

    func testAVersionWithNoFolderToNameItKeepsItsOwnName() {
        XCTAssertEqual(name("/usr/local/bin/2.1.332"), "2.1.332")
        XCTAssertEqual(name("/2.1.332"), "2.1.332")
    }

    func testEveryVersionOfTheSameToolHasTheSameName() {
        let versions = ["2.1.330", "2.1.331", "2.1.332"].map { name("/Users/dana/.local/share/claude/versions/\($0)") }
        XCTAssertEqual(Set(versions), ["claude"])
    }

    func testAReverseDNSExecutableTakesTheNameItsBundleGivesIt() {
        XCTAssertEqual(name(gpuTask, bundles: [gpuTaskBundle: "GPU Host Task"]), "GPU Host Task")
    }

    func testAReverseDNSExecutableStaysAsItIsWhenItsBundleGivesNoCleanerName() {
        let reverseDNS = "com.apple.gpusw.ParavirtualizedGraphicsGPUTask"
        XCTAssertEqual(name(gpuTask), reverseDNS)
        XCTAssertEqual(name(gpuTask, bundles: [gpuTaskBundle: reverseDNS]), reverseDNS)
        XCTAssertEqual(name(gpuTask, bundles: [gpuTaskBundle: ""]), reverseDNS)
        XCTAssertEqual(name("/usr/libexec/com.apple.helper.daemon", bundles: ["/usr/libexec": "Helper"]), "com.apple.helper.daemon")
    }

    func testOnlyDigitsAndDotsMakeAVersionNumber() {
        XCTAssertTrue(ProgramName.isVersionNumber("2.1.332"))
        XCTAssertTrue(ProgramName.isVersionNumber("12"))
        XCTAssertFalse(ProgramName.isVersionNumber("v2.1"))
        XCTAssertFalse(ProgramName.isVersionNumber("..."))
        XCTAssertFalse(ProgramName.isVersionNumber("node"))
    }

    func testAReverseDNSNameStartsWithALowercaseDomainAndHasThreeParts() {
        XCTAssertTrue(ProgramName.isReverseDNS("com.apple.gpusw.ParavirtualizedGraphicsGPUTask"))
        XCTAssertFalse(ProgramName.isReverseDNS("GPU Host Task"))
        XCTAssertFalse(ProgramName.isReverseDNS("2.1.332"))
        XCTAssertFalse(ProgramName.isReverseDNS("node.js"))
        XCTAssertFalse(ProgramName.isReverseDNS("com..apple"))
    }
}
