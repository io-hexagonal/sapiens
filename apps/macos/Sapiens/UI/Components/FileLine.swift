// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct FileLine: View {
    let words: String
    var showInFinder: (() -> Void)?

    var body: some View {
        HStack(spacing: Spacing.betweenActions) {
            Text(verbatim: words)
                .textStyle(.small)
                .textSelection(.enabled)
            if let showInFinder {
                Button("Show in Finder", action: showInFinder)
                    .buttonStyle(.plain)
                    .foregroundStyle(Palette.onGlassSecondary)
                    .textStyle(.small)
            }
        }
    }
}

#if DEBUG
#Preview {
    OnGlass(depth: .deep) { FileLine(words: PreviewFixtures.reportFile.lastPathComponent) {} }
}
#endif
