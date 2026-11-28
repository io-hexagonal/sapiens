// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct ServiceMarkRow: View {
    private static let overlapOfTheMarksClearSpace: CGFloat = 6

    let services: [String]
    var side = ImageSize.serviceMark

    var body: some View {
        HStack(spacing: -Self.overlapOfTheMarksClearSpace) {
            ForEach(services, id: \.self) { service in
                ServiceMark(service: service, side: side)
            }
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(services.joined(separator: ", "))
    }
}

#if DEBUG
#Preview {
    OnGlass { ServiceMarkRow(services: ["OpenAI", "Deepgram", "A service with no mark"]) }
}
#endif
