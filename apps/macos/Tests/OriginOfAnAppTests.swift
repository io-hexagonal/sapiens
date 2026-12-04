// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class OriginOfAnAppTests: XCTestCase {
    private let iconOfTheBundle = "data:image/png;base64,AAAA"

    private func origin(_ roots: Set<String>, launcher: String? = nil, isWorkForTheAppsThatShowWebContent: Bool = false,
                        signatures: [String: Signature] = [:], signedByApple: Set<String> = []) -> Origin {
        OriginOfAnApp.from(roots: roots, launcher: launcher, isWorkForTheAppsThatShowWebContent: isWorkForTheAppsThatShowWebContent,
                           readings: OriginOfAnApp.Readings(signature: { signatures[$0] ?? .unknown },
                                                            isSignedByApple: signedByApple.contains,
                                                            icon: { $0.hasSuffix(".app") ? self.iconOfTheBundle : nil }))
    }

    func testANameCarriedByMoreThanOneAppBundleHasATwin() {
        XCTAssertTrue(origin(["/Applications/Editor.app", "/Users/dana/Downloads/Editor.app"]).hasNameTwin)
        XCTAssertTrue(origin(["/Applications/Editor.app", "/Applications/Old/Editor.app", "/usr/local/bin/editor"]).hasNameTwin)
    }

    func testTheProgramsOfOneCopyNeverMakeATwinHoweverManyFoldersTheyAreIn() {
        XCTAssertFalse(origin(["/Applications/Editor.app"]).hasNameTwin)
        XCTAssertFalse(origin(["/Applications/Editor.app", "/usr/local/bin/editor"]).hasNameTwin)
        XCTAssertFalse(origin(["/usr/local/bin/editor", "/opt/homebrew/bin/editor"]).hasNameTwin, "no bundle says these are two copies")
        XCTAssertFalse(origin([]).hasNameTwin)
    }

    func testTheOriginDescribesTheProgramWhoseLocationSortsFirst() {
        let inApplications = "/Applications/Editor.app"
        let downloaded = "/private/tmp/Editor.app"
        let described = origin([downloaded, inApplications], signatures: [inApplications: .developer, downloaded: .unsigned])
        XCTAssertEqual(described.location, inApplications)
        XCTAssertEqual(described.signature, .developer)
        XCTAssertFalse(described.isInUnusualPlace)

        let onlyDownloaded = origin([downloaded], signatures: [downloaded: .unsigned])
        XCTAssertEqual(onlyDownloaded.location, downloaded)
        XCTAssertEqual(onlyDownloaded.signature, .unsigned)
        XCTAssertTrue(onlyDownloaded.isInUnusualPlace)
    }

    func testALocationInTheHomeFolderIsShortenedForDisplay() {
        let inTheHomeFolder = NSHomeDirectory() + "/Applications/Editor.app"
        XCTAssertEqual(origin([inTheHomeFolder]).location, "~/Applications/Editor.app")
    }

    func testAnAppWithNoProgramKnownSaysNothingButItsLauncher() {
        let unknown = origin([], launcher: "Terminal")
        XCTAssertEqual(unknown.launcher, "Terminal")
        XCTAssertEqual(unknown.location, "")
        XCTAssertEqual(unknown.signature, .unknown)
        XCTAssertFalse(unknown.isInUnusualPlace)
        XCTAssertFalse(unknown.isPartOfTheOperatingSystem)
        XCTAssertNil(unknown.icon)
    }

    func testTheLauncherAndTheIconOfTheBundleAreCarriedAsRead() {
        let editor = origin(["/Applications/Editor.app"], launcher: "Terminal")
        XCTAssertEqual(editor.launcher, "Terminal")
        XCTAssertEqual(editor.icon, iconOfTheBundle)
        XCTAssertNil(origin(["/usr/local/bin/editor"]).icon, "a program outside any bundle has no icon")
        XCTAssertNil(origin(["/Applications/Editor.app"]).launcher)
    }

    func testAnAppIsAPartOfTheOperatingSystemOnlyWhenEveryProgramUnderItsNameIs() {
        let agent = "/usr/libexec/searchpartyd"
        let impostor = "/Users/dana/Library/searchpartyd"
        XCTAssertTrue(origin([agent], signedByApple: [agent]).isPartOfTheOperatingSystem)
        XCTAssertFalse(origin([agent], signedByApple: []).isPartOfTheOperatingSystem)
        XCTAssertFalse(origin([agent, impostor], signedByApple: [agent, impostor]).isPartOfTheOperatingSystem)
    }

    func testTheSharedWebKitHelpersAreNeverAPartOfTheOperatingSystemAndHaveNoIcon() {
        let helper = "/System/Library/Frameworks/WebKit.framework/Versions/A/XPCServices/com.apple.WebKit.WebContent.xpc"
        let bundleOfHelpers = "/System/Library/Frameworks/WebKit.framework/Helpers.app"
        XCTAssertTrue(origin([helper], signedByApple: [helper]).isPartOfTheOperatingSystem, "the same program under another name is one")
        let helpers = origin([helper, bundleOfHelpers], isWorkForTheAppsThatShowWebContent: true,
                             signatures: [bundleOfHelpers: .developer], signedByApple: [helper, bundleOfHelpers])
        XCTAssertFalse(helpers.isPartOfTheOperatingSystem)
        XCTAssertNil(helpers.icon)
        XCTAssertEqual(helpers.location, bundleOfHelpers)
        XCTAssertEqual(helpers.signature, .developer)
    }
}
