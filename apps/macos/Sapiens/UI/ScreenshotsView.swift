// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

/// Today's screenshots (one per display per capture) and any screen recordings.
struct ScreenshotsView: View {
    @Environment(TrackingEngine.self) private var engine
    @Environment(ActivityStore.self) private var store
    @Environment(Permissions.self) private var permissions

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                HStack {
                    Button("Capture now") { engine.screenshots.captureNow() }
                        .disabled(!permissions.screenRecording)
                    if !permissions.screenRecording {
                        Text("Screen Recording permission is not granted.").foregroundStyle(.orange)
                    }
                    Spacer()
                    Button("Show files in Finder") { NSWorkspace.shared.open(ActivityStore.mediaDirectory) }
                }

                let shots = Array(store.todayScreenshots.reversed())
                if shots.isEmpty {
                    EmptyNote("No screenshots today.")
                } else {
                    LazyVGrid(columns: [GridItem(.adaptive(minimum: 240), spacing: 12)], spacing: 12) {
                        ForEach(shots) { shot in
                            VStack(alignment: .leading, spacing: 4) {
                                ScreenshotThumbnail(url: store.mediaURL(shot.fileName))
                                Text("\(Format.time(shot.takenAt)) · Display \(shot.displayIndex)\(shot.trigger.map { " · " + $0.label } ?? "")")
                                    .font(.caption)
                                    .foregroundStyle(.secondary)
                            }
                            .onTapGesture(count: 2) { NSWorkspace.shared.open(store.mediaURL(shot.fileName)) }
                        }
                    }
                }

                if !store.recordings.isEmpty {
                    GroupBox("Screen recordings") {
                        VStack(spacing: 6) {
                            ForEach(store.recordings.reversed()) { recording in
                                HStack {
                                    Text(recording.start.formatted(date: .abbreviated, time: .standard))
                                    Text(recording.end.map { Format.duration($0.timeIntervalSince(recording.start)) } ?? "recording…")
                                        .foregroundStyle(.secondary)
                                    Spacer()
                                    Button("Open") { NSWorkspace.shared.open(store.mediaURL(recording.fileName)) }
                                        .disabled(recording.end == nil)
                                }
                            }
                        }
                        .padding(.top, 6)
                    }
                }
            }
            .padding(20)
        }
        .onAppear { permissions.refresh() }
    }
}

private struct ScreenshotThumbnail: View {
    let url: URL
    @State private var image: NSImage?

    var body: some View {
        ZStack {
            RoundedRectangle(cornerRadius: 8).fill(.quaternary)
            if let image {
                Image(nsImage: image).resizable().scaledToFit().clipShape(RoundedRectangle(cornerRadius: 8))
            }
        }
        .aspectRatio(16 / 10, contentMode: .fit)
        .task { image = NSImage(contentsOf: url) }
    }
}
