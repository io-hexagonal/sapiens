// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct ServiceMark: View {
    private static let folderInTheAssetCatalog = "ServiceMarks"
    private static let shareOfTheBoxAPlainMarkFills = 0.6
    private static let shareOfThePlainMarkItsLetterFills = 0.62

    let service: String
    var side = ImageSize.serviceMark

    var body: some View {
        mark
            .frame(width: side, height: side)
            .help(service)
            .accessibilityElement()
            .accessibilityLabel(service)
    }

    @ViewBuilder private var mark: some View {
        let imageName = "\(Self.folderInTheAssetCatalog)/\(service)"
        if AssetCatalog.holdsAnImage(named: imageName) {
            AssetCatalog.image(imageName)
                .renderingMode(.template)
                .resizable()
                .aspectRatio(contentMode: .fit)
                .foregroundStyle(Palette.onGlass)
        } else {
            let plainSide = side * Self.shareOfTheBoxAPlainMarkFills
            Text(verbatim: monogram)
                .font(.monogram(height: plainSide * Self.shareOfThePlainMarkItsLetterFills))
                .foregroundStyle(Palette.onGlass)
                .frame(width: plainSide, height: plainSide)
                .overlay(Circle().strokeBorder(Palette.glassLine, lineWidth: MarkSize.hairline))
        }
    }

    private var monogram: String {
        service.first { $0.isLetter || $0.isNumber }.map { String($0).uppercased() } ?? "?"
    }
}

#if DEBUG
#Preview {
    OnGlass { ServiceMark(service: "GitHub Copilot") }
}
#endif
