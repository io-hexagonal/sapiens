// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

final class AssetCatalog {
    static let bundle = Bundle(for: AssetCatalog.self)

    static func image(_ name: String) -> Image {
        Image(name, bundle: bundle)
    }

    static func holdsAnImage(named name: String) -> Bool {
        bundle.image(forResource: name) != nil
    }
}
