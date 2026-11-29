// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI
import XCTest

@MainActor
final class GlassCandidatesRenders: XCTestCase {
    private struct SystemDarkGlass: NSViewRepresentable {
        func makeNSView(context: Context) -> NSVisualEffectView {
            let view = NSVisualEffectView()
            view.material = .hudWindow
            view.blendingMode = .withinWindow
            view.state = .active
            view.appearance = NSAppearance(named: .darkAqua)
            return view
        }

        func updateNSView(_ view: NSVisualEffectView, context: Context) {}
    }

    private func invited(on glass: some View) -> some View {
        SessionWindow(screen: .invited(PreviewFixtures.invitation()), readiness: PreviewFixtures.readiness, coverage: PreviewFixtures.coverageBeforeTheFirstSecond)
            .environment(\.glassIsDrawnByTheView, false)
            .background { glass }
    }

    func testCandidateAMaterialUnderTheFill() throws {
        try ScreenRendering.render(invited(on: WindowGlass(depth: .glass)), named: "glass-candidate-a")
    }

    func testCandidateBLiquidGlassTintedBlack() throws {
        guard #available(macOS 26, *) else { throw XCTSkip("Liquid Glass needs macOS 26.") }
        let glass = Rectangle().fill(.clear).glassEffect(.regular.tint(.black.opacity(0.8)), in: .rect)
        try ScreenRendering.render(invited(on: glass), named: "glass-candidate-b")
    }

    func testCandidateCSystemDarkGlass() throws {
        let glass = ZStack {
            SystemDarkGlass()
            Rectangle().fill(GlassDepth.glass.fill)
        }
        try ScreenRendering.render(invited(on: glass), named: "glass-candidate-c")
        try ScreenRendering.renderThroughAppKit(invited(on: glass), named: "glass-candidate-c-drawn-by-appkit")
    }
}
