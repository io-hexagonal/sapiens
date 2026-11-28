// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct CompanyLogo: View {
    private static let shareOfTheSideRounded = 0.22

    let imageData: Data?
    var side = ImageSize.companyLogo

    var body: some View {
        if let imageData, let image = NSImage(data: imageData) {
            let square = RoundedRectangle(cornerRadius: side * Self.shareOfTheSideRounded, style: .continuous)
            Image(nsImage: image)
                .resizable()
                .interpolation(.high)
                .aspectRatio(contentMode: .fit)
                .frame(width: side, height: side)
                .clipShape(square)
                .overlay(square.strokeBorder(Palette.glassLine, lineWidth: MarkSize.hairline))
                .accessibilityHidden(true)
        }
    }
}

#if DEBUG
#Preview {
    OnGlass { CompanyLogo(imageData: PreviewFixtures.invitation().logoImageData) }
}
#endif
