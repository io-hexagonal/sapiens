// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

enum GlassDepth {
    case glass, deep

    var fill: Color {
        switch self {
        case .glass: Palette.glassFill
        case .deep: Palette.deepGlassFill
        }
    }
}

struct WindowGlass: View {
    let depth: GlassDepth

    @Environment(\.accessibilityReduceTransparency) private var reducesTransparency

    var body: some View {
        if reducesTransparency {
            Palette.glassUnderReducedTransparency
        } else {
            ZStack {
                Rectangle().fill(.ultraThinMaterial)
                Rectangle().fill(depth.fill)
            }
        }
    }
}

extension EnvironmentValues {
    @Entry var glassIsDrawnByTheView = false
}

private struct WindowGlassBackground: ViewModifier {
    let depth: GlassDepth

    @Environment(\.glassIsDrawnByTheView) private var glassIsDrawnByTheView

    func body(content: Content) -> some View {
        if glassIsDrawnByTheView {
            content.background { WindowGlass(depth: depth).ignoresSafeArea() }
        } else {
            content.containerBackground(for: .window) { WindowGlass(depth: depth) }
        }
    }
}

extension View {
    func windowGlass(_ depth: GlassDepth) -> some View {
        modifier(WindowGlassBackground(depth: depth))
    }
}

extension ToolbarContent {
    @ToolbarContentBuilder
    func withoutTheSystemsGlass() -> some ToolbarContent {
        if #available(macOS 26, *) {
            sharedBackgroundVisibility(.hidden)
        } else {
            self
        }
    }
}
