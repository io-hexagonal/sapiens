// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

struct MarbleOnGlass: ShapeStyle {
    let share: Double
    let shareUnderIncreasedContrast: Double

    func resolve(in environment: EnvironmentValues) -> Color {
        Palette.marble.opacity(environment.colorSchemeContrast == .increased ? shareUnderIncreasedContrast : share)
    }
}
