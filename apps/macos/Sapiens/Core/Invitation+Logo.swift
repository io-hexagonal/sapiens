// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

extension Invitation {
    var logoImageData: Data? {
        guard let logo, let startOfTheImage = logo.firstIndex(of: ",") else { return nil }
        return Data(base64Encoded: String(logo[logo.index(after: startOfTheImage)...]))
    }
}
