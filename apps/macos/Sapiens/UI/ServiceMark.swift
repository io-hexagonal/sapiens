// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct ServiceMark: View {
    private static let folderInTheAssetCatalog = "ServiceMarks"
    private static let shareOfTheBoxAPlainMarkFills = 0.6
    private static let shareOfThePlainMarkItsLetterFills = 0.62

    let service: String
    var side: CGFloat = 22

    var body: some View {
        mark
            .frame(width: side, height: side)
            .help(service)
            .accessibilityElement()
            .accessibilityLabel(service)
    }

    @ViewBuilder private var mark: some View {
        let imageName = "\(Self.folderInTheAssetCatalog)/\(service)"
        if NSImage(named: imageName) != nil {
            Image(imageName)
                .renderingMode(.template)
                .resizable()
                .aspectRatio(contentMode: .fit)
        } else {
            let plainSide = side * Self.shareOfTheBoxAPlainMarkFills
            Text(monogram)
                .font(.system(size: plainSide * Self.shareOfThePlainMarkItsLetterFills, weight: .semibold))
                .frame(width: plainSide, height: plainSide)
                .overlay(Circle().strokeBorder(.secondary, lineWidth: 1))
        }
    }

    private var monogram: String {
        service.first { $0.isLetter || $0.isNumber }.map { String($0).uppercased() } ?? "?"
    }
}
