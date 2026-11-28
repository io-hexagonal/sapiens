// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct FocusLaneRow: View {
    let lane: ReportWording.FocusLane

    var body: some View {
        HStack(spacing: Spacing.betweenColumns) {
            Text(verbatim: lane.app)
                .textStyle(.bodyEmphasis)
                .lineLimit(1)
                .frame(width: Width.nameOfAFocusLane, alignment: .leading)
            track
            Text(verbatim: lane.timeInFront)
                .textStyle(.measure)
                .frame(width: Width.timeOfAFocusLane, alignment: .trailing)
        }
        .padding(.vertical, Spacing.aroundARow)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(lane.inWords)
    }

    private var track: some View {
        GeometryReader { space in
            ZStack(alignment: .leading) {
                Capsule().fill(Palette.glassLine)
                ForEach(lane.stretches.indices, id: \.self) { index in
                    let stretch = lane.stretches[index]
                    Rectangle()
                        .fill(Palette.onGlass)
                        .frame(width: max(MarkSize.narrowestStretchInFocus, space.size.width * stretch.widthShare))
                        .offset(x: space.size.width * stretch.startShare)
                }
            }
            .clipShape(Capsule())
        }
        .frame(height: MarkSize.focusTrack)
    }
}

#if DEBUG
#Preview {
    OnGlass(depth: .deep) {
        VStack(spacing: 0) {
            ForEach(ReportWording(report: PreviewFixtures.reportOfASession.report).focusLanes) { lane in
                FocusLaneRow(lane: lane)
            }
        }
        .frame(width: Width.invitationFlow - 2 * Spacing.windowSides)
    }
}
#endif
