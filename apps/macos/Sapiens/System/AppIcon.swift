// SPDX-License-Identifier: AGPL-3.0-only
import AppKit
import ImageIO
import UniformTypeIdentifiers

enum AppIcon {
    private static let mostBytesTheFormatAllows = 8192
    private static let sidesToTryInPixels = [64, 56, 48, 40, 32]
    private static let dataURLStart = "data:image/png;base64,"
    private static let suffixOfAnAppBundle = ".app"

    static func pngDataURL(ofBundleAt root: String) -> String? {
        var isFolder: ObjCBool = false
        guard root.hasSuffix(suffixOfAnAppBundle), FileManager.default.fileExists(atPath: root, isDirectory: &isFolder),
              isFolder.boolValue else { return nil }
        let icon = NSWorkspace.shared.icon(forFile: root)
        let fitting = sidesToTryInPixels.lazy.compactMap { png(of: icon, side: $0) }.first { $0.count <= mostBytesTheFormatAllows }
        return fitting.map { dataURLStart + $0.base64EncodedString() }
    }

    private static func png(of icon: NSImage, side: Int) -> Data? {
        var square = CGRect(x: 0, y: 0, width: side, height: side)
        guard let image = icon.cgImage(forProposedRect: &square, context: nil, hints: nil),
              let sRGB = CGColorSpace(name: CGColorSpace.sRGB),
              let canvas = CGContext(data: nil, width: side, height: side, bitsPerComponent: 8, bytesPerRow: 0, space: sRGB,
                                     bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) else { return nil }
        canvas.interpolationQuality = .high
        canvas.draw(image, in: CGRect(x: 0, y: 0, width: side, height: side))
        guard let drawn = canvas.makeImage() else { return nil }
        let written = NSMutableData()
        guard let destination = CGImageDestinationCreateWithData(written, UTType.png.identifier as CFString, 1, nil) else { return nil }
        CGImageDestinationAddImage(destination, drawn, nil)
        return CGImageDestinationFinalize(destination) ? written as Data : nil
    }
}
