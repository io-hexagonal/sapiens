// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct ScreenFrame<Content: View>: View {
    let width: CGFloat
    let depth: GlassDepth
    var title = "Sapiens"
    let actions: ActionBar
    @ViewBuilder let content: Content

    var body: some View {
        VStack(spacing: 0) {
            HeightUpToALimit(limit: Height.tallestContentBeforeItScrolls) {
                ViewThatFits(in: .vertical) {
                    paddedContent
                    ScrollView { paddedContent }
                }
            }
            actions
                .padding(.horizontal, Spacing.windowSides)
                .padding(.top, Spacing.aboveTheActions)
                .padding(.bottom, Spacing.windowBottom)
        }
        .frame(width: width)
        .navigationTitle(title)
        .toolbar(removing: .title)
        .toolbar {
            ToolbarItem(placement: .principal) { WindowTitle(title: title) }
                .withoutTheSystemsGlass()
        }
        .windowGlass(depth)
    }

    private var paddedContent: some View {
        VStack(alignment: .leading, spacing: 0) { content }
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(.horizontal, Spacing.windowSides)
            .padding(.top, Spacing.windowTop)
            .fixedSize(horizontal: false, vertical: true)
    }
}

#if DEBUG
#Preview {
    ScreenFrame(width: Width.standingAlone, depth: .glass, actions: ActionBar(primary: ScreenAction("Close") {})) {
        ScreenHeading(display: "This link could not be opened", sub: LinkRefusalWording(PreviewFixtures.refusals[0]).whatIsWrong)
    }
    .environment(\.glassIsDrawnByTheView, true)
}
#endif
