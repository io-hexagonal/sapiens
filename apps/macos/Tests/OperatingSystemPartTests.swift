// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class OperatingSystemPartTests: XCTestCase {
    private let biomeAgent = "/System/Library/PrivateFrameworks/BiomeStreams.framework/Support/BiomeAgent"
    private let gpuTask = "/System/Library/Frameworks/ParavirtualizedGraphics.framework/Versions/A/XPCServices/"
        + "com.apple.gpusw.ParavirtualizedGraphicsGPUTask.xpc/Contents/MacOS/com.apple.gpusw.ParavirtualizedGraphicsGPUTask"

    private func isPart(_ roots: Set<String>, signedByApple: Set<String>? = nil) -> Bool {
        OperatingSystemPart.isAmong(roots: roots) { (signedByApple ?? roots).contains($0) }
    }

    func testAnAppleSignedProgramInTheFoldersOfTheOperatingSystemIsAPartOfIt() {
        XCTAssertTrue(isPart([biomeAgent]))
        XCTAssertTrue(isPart([gpuTask]))
        XCTAssertTrue(isPart(["/usr/libexec/searchpartyd"]))
        XCTAssertTrue(isPart(["/sbin/launchd"]))
        XCTAssertTrue(isPart(["/System/Library/CoreServices/Finder.app"]))
        XCTAssertTrue(isPart(["/Library/Apple/System/Library/CoreServices/XProtect.app"]))
    }

    func testAProgramNotSignedByAppleIsNotAPartOfTheOperatingSystemWhereverItIs() {
        XCTAssertFalse(isPart([biomeAgent], signedByApple: []))
        XCTAssertFalse(isPart(["/usr/libexec/helperd"], signedByApple: []))
    }

    func testAnAppleSignedProgramOutsideTheFoldersOfTheOperatingSystemIsNotAPartOfIt() {
        XCTAssertFalse(isPart(["/Users/dana/Library/Application Support/com.apple.siri.helper"]))
        XCTAssertFalse(isPart(["/usr/local/bin/BiomeAgent"]))
        XCTAssertFalse(isPart(["/Library/Developer/CommandLineTools/usr/bin/python3"]))
        XCTAssertFalse(isPart(["/Applications/Numbers.app"]))
        XCTAssertFalse(isPart(["/opt/homebrew/bin/curl"]))
    }

    func testTheAppsPeopleOpenAreNotPartsOfTheOperatingSystemEvenFromApple() {
        XCTAssertFalse(isPart(["/System/Applications/Notes.app"]))
        XCTAssertFalse(isPart(["/System/Applications/Utilities/Terminal.app"]))
        XCTAssertFalse(isPart(["/System/Volumes/Preboot/Cryptexes/App/System/Applications/Safari.app"]))
        XCTAssertFalse(isPart(["/System/Cryptexes/App/System/Applications/Safari.app"]))
        XCTAssertFalse(isPart(["/System/Library/CoreServices/Applications/Keychain Access.app"]))
    }

    func testAnAppIsAPartOfTheOperatingSystemOnlyWhenEveryProgramWithItsNameIs() {
        let impostor = "/Users/dana/Library/BiomeStreams/BiomeAgent"
        XCTAssertFalse(isPart([biomeAgent, impostor], signedByApple: [biomeAgent]))
        XCTAssertFalse(isPart([biomeAgent, impostor]), "a program outside the folders of the operating system")
        XCTAssertFalse(isPart([]), "an app with no program known is not known to be a part")
    }

    func testTheSignatureIsReadOnlyForProgramsInTheFoldersOfTheOperatingSystem() {
        var rootsAskedAbout: [String] = []
        _ = OperatingSystemPart.isAmong(roots: ["/Applications/Xcode.app"]) { rootsAskedAbout.append($0); return true }
        _ = OperatingSystemPart.isAmong(roots: ["/System/Applications/Notes.app"]) { rootsAskedAbout.append($0); return true }
        _ = OperatingSystemPart.isAmong(roots: [biomeAgent]) { rootsAskedAbout.append($0); return true }
        XCTAssertEqual(rootsAskedAbout, [biomeAgent])
    }
}
