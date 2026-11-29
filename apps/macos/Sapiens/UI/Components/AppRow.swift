// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct AppRow<Below: View>: View {
    let name: String
    var use: String?
    var isInAReport = false
    var isNew = false
    var status: StatusLabel?
    @ViewBuilder var below: Below

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            HStack(alignment: .center, spacing: Spacing.betweenRows) {
                VStack(alignment: .leading, spacing: 1) {
                    Text(verbatim: name)
                        .foregroundStyle(isNew ? Palette.ember : Palette.onGlass)
                        .textStyle(isInAReport ? .findingName : .bodyEmphasis)
                    if let use {
                        Text(verbatim: use).textStyle(.reason).fixedSize(horizontal: false, vertical: true)
                    }
                }
                .frame(maxWidth: .infinity, alignment: .leading)
                if let status { status }
            }
            .accessibilityElement(children: .combine)
            below
        }
        .padding(.vertical, Spacing.aroundARow)
    }
}

extension AppRow where Below == EmptyView {
    init(name: String, use: String? = nil, isInAReport: Bool = false, isNew: Bool = false, status: StatusLabel) {
        self.init(name: name, use: use, isInAReport: isInAReport, isNew: isNew, status: status) { EmptyView() }
    }
}

#if DEBUG
#Preview {
    OnGlass(depth: .deep) {
        AppRow(name: "Code", use: "Contacted GitHub Copilot.", status: StatusLabel(kind: .finding(.aiUse), words: "Uses AI services"))
            .frame(width: Width.invitationFlow - 2 * Spacing.windowSides)
    }
}
#endif
