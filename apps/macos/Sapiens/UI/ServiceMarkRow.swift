// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct ServiceMarkRow: View {
    private static let overlapOfTheMarksClearSpace: CGFloat = 6

    let services: [String]
    var side: CGFloat = 22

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
