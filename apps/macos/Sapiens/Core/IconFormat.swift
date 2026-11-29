// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum IconFormat {
    static let mostBytes = 8192
    private static let dataURLStart = "data:image/png;base64,"

    static func dataURL(ofPNG png: Data) -> String? {
        png.count <= mostBytes ? dataURLStart + png.base64EncodedString() : nil
    }
}
