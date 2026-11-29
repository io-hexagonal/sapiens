// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI
import XCTest

@MainActor
final class TitleBarRenders: XCTestCase {
    private static let secondsForTheWindowToSettle: TimeInterval = 1

    private func renderInARealWindow(_ screen: Screen, named name: String) throws {
        let folder = try ScreenRendering.outputFolder()
        let content = SessionWindow(screen: screen, readiness: PreviewFixtures.readiness, coverage: PreviewFixtures.coverageOfAFullSession)
            .withThePreviewsObjects()
            .environment(\.glassIsDrawnByTheView, false)
        let window = NSWindow(contentViewController: NSHostingController(rootView: content))
        window.styleMask = [.titled, .closable, .miniaturizable, .fullSizeContentView]
        window.appearance = NSAppearance(named: .darkAqua)
        window.orderFront(nil)
        defer { window.close() }
        RunLoop.main.run(until: Date().addingTimeInterval(Self.secondsForTheWindowToSettle))
        let frame = try XCTUnwrap(window.contentView?.superview)
        let bitmap = try XCTUnwrap(frame.bitmapImageRepForCachingDisplay(in: frame.bounds))
        frame.cacheDisplay(in: frame.bounds, to: bitmap)
        try XCTUnwrap(bitmap.representation(using: .png, properties: [:])).write(to: folder.appendingPathComponent("\(name).png"))
    }

    func testTheTitleSitsInTheTitleBarWithNothingBehindIt() throws {
        try renderInARealWindow(.session(PreviewFixtures.invitation(level: .full), startedAt: PreviewFixtures.startedAt,
                                         endsAt: PreviewFixtures.endsAt, hasALinkSetAside: false),
                                named: "title-bar-session")
    }

    func testTheRehearsalsTitleSitsInTheTitleBarWithNothingBehindIt() throws {
        try renderInARealWindow(.rehearsal(PreviewFixtures.invitation(level: .full), startedAt: Date()), named: "title-bar-rehearsal")
    }
}
