// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

enum Spacing {
    static let unit: CGFloat = 4
    static let betweenRows: CGFloat = 12
    static let insideAPanel: CGFloat = 16
    static let windowSides: CGFloat = 32
    static let windowTop: CGFloat = 22
    static let windowBottom: CGFloat = 30
    static let betweenColumns: CGFloat = 26
    static let underTheDisplay: CGFloat = 6
    static let underTheSub: CGFloat = 18
    static let aboveTheActions: CGFloat = 22
    static let betweenActions: CGFloat = 10
    static let aboveAPanelsText: CGFloat = 14
    static let underAColumnHeading: CGFloat = 8
    static let aroundAListItem: CGFloat = 5
    static let aroundARow: CGFloat = 11
    static let betweenSeenAndMeasure: CGFloat = 24
    static let aboveALedger: CGFloat = 14
    static let betweenALabelsDotAndText: CGFloat = 7
    static let besideALogo: CGFloat = 10
    static let besideAServiceMark: CGFloat = 8
}

enum Height {
    static let tallestContentBeforeItScrolls: CGFloat = 640
}

enum Width {
    static let invitationFlow: CGFloat = 720
    static let standingAlone: CGFloat = 500
    static let menuBarPanel: CGFloat = 336
    static let markColumn: CGFloat = 24
    static let nameOfAFocusLane: CGFloat = 176
    static let timeOfAFocusLane: CGFloat = 88
}

enum MarkSize {
    static let windowTitle: CGFloat = 14
    static let checklist: CGFloat = 18
    static let labelDot: CGFloat = 7
    static let hollowDot: CGFloat = 6
    static let stroke: CGFloat = 1.5
    static let dash: [CGFloat] = [3, 2]
    static let liveHalo: CGFloat = 3
    static let hairline: CGFloat = 1
    static let focusTrack: CGFloat = 8
    static let narrowestStretchInFocus: CGFloat = 2
}

enum LabelPadding {
    static let vertical: CGFloat = 4
    static let horizontal: CGFloat = 11
}

enum ImageSize {
    static let companyLogo: CGFloat = 28
    static let serviceMark: CGFloat = 22
    static let markOnTheFirstScreen: CGFloat = 56
}
