// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI
import XCTest

@MainActor
enum ScreenRendering {
    private static let variableNamingTheOutputFolder = "SAPIENS_RENDER_SCREENS"
    private static let pixelsPerPoint: CGFloat = 2
    private static let marginAroundTheWindow: CGFloat = 48
    private static let cornerOfTheWindow: CGFloat = 12
    private static let shadowOfTheWindow: CGFloat = 30

    private static let backdrop = NSImage(contentsOf: PreviewFixtures.repositoryRoot.appendingPathComponent("docs/assets/backdrop.png"))

    static func outputFolder() throws -> URL {
        guard let path = ProcessInfo.processInfo.environment[variableNamingTheOutputFolder], !path.isEmpty else {
            throw XCTSkip("Set \(variableNamingTheOutputFolder) to a folder to render the screens into.")
        }
        let folder = URL(fileURLWithPath: path, isDirectory: true)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        return folder
    }

    static func render(_ window: some View, named name: String) throws {
        let folder = try outputFolder()
        let renderer = ImageRenderer(content: scene(around: window))
        renderer.scale = pixelsPerPoint
        guard let image = renderer.cgImage else { return XCTFail("\(name) did not render") }
        try write(NSBitmapImageRep(cgImage: image), to: folder.appendingPathComponent("\(name).png"))
    }

    static func renderThroughAppKit(_ window: some View, named name: String) throws {
        let folder = try outputFolder()
        let host = NSHostingView(rootView: scene(around: window))
        host.appearance = NSAppearance(named: .darkAqua)
        host.frame = NSRect(origin: .zero, size: host.fittingSize)
        host.layoutSubtreeIfNeeded()
        let bitmap = try XCTUnwrap(host.bitmapImageRepForCachingDisplay(in: host.bounds))
        host.cacheDisplay(in: host.bounds, to: bitmap)
        try write(bitmap, to: folder.appendingPathComponent("\(name).png"))
    }

    private static func write(_ bitmap: NSBitmapImageRep, to file: URL) throws {
        try XCTUnwrap(bitmap.representation(using: .png, properties: [:])).write(to: file)
    }

    private static func scene(around window: some View) -> some View {
        window
            .withThePreviewsObjects()
            .clipShape(RoundedRectangle(cornerRadius: cornerOfTheWindow, style: .continuous))
            .shadow(color: .black.opacity(0.5), radius: shadowOfTheWindow, y: shadowOfTheWindow / 2)
            .padding(marginAroundTheWindow)
            .background {
                if let backdrop {
                    Image(nsImage: backdrop).resizable().aspectRatio(contentMode: .fill)
                }
            }
            .clipped()
    }
}
