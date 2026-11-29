// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class InstallPlaceTests: XCTestCase {
    func testAnAppInTheApplicationsFolderOfAHomeFolderIsInNoUnusualPlace() {
        XCTAssertFalse(InstallPlace.isUnusual(root: "/Users/dana/Applications/Notes.app"))
    }

    func testAnAppInTheApplicationsFolderOfTheMacIsInNoUnusualPlace() {
        XCTAssertFalse(InstallPlace.isUnusual(root: "/Applications/Notes.app"))
    }

    func testAnAppInAnotherFolderOfAHomeFolderIsInAnUnusualPlace() {
        XCTAssertTrue(InstallPlace.isUnusual(root: "/Users/dana/Downloads/Notes.app"))
    }
}
