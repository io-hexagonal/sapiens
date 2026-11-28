// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI
import XCTest

@MainActor
final class RemovalScreenRenders: XCTestCase {
    private func render(_ progress: Removal.Progress, named name: String) throws {
        try ScreenRendering.render(RemovalScreen(progress: progress), named: name)
    }

    func testRemoval() throws {
        try render(Removal.Progress(hasReports: true, hasTheNetworkObserver: true), named: "removal")
        try render(Removal.Progress(hasReports: true, hasTheNetworkObserver: true, copy: .kept), named: "removal-copy-kept")
        try render(Removal.Progress(hasReports: true, copy: .notMade(reason: "You don't have permission to save the file in the folder Desktop.")),
                   named: "removal-copy-not-made")
        try render(Removal.Progress(), named: "removal-with-nothing-kept")
    }

    func testWhatStayedAfterRemoving() throws {
        try render(Removal.Progress(whatStayed: [.app(reason: "The file couldn't be moved to the Trash.")]), named: "removal-app-stayed")
        try render(Removal.Progress(whatStayed: [.networkObserver(reason: "The operation couldn't be completed. (OSSystemExtensionErrorDomain error 1.)"),
                                                 .app(reason: "The file couldn't be moved to the Trash.")]),
                   named: "removal-network-observer-and-app-stayed")
    }
}
