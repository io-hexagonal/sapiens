// SPDX-License-Identifier: AGPL-3.0-only
import SwiftUI

/// When apps used the microphone or played audio, and when the camera was on, today.
/// Status only: no audio or video is captured.
struct DevicesView: View {
    @Environment(ActivityStore.self) private var store

    var body: some View {
        let usage = Array(store.todayDeviceUsage.reversed())
        if usage.isEmpty {
            ContentUnavailableView("No microphone, audio or camera use today", systemImage: "mic.slash",
                                   description: Text("Only the on/off status is recorded while you are clocked in."))
        } else {
            Table(usage) {
                TableColumn("Activity") { item in
                    Label(Self.label(item.device), systemImage: Self.icon(item.device))
                }
                TableColumn("Application") { Text($0.appName ?? "—") }
                TableColumn("Started") { Text(Format.time($0.start)).monospacedDigit() }
                TableColumn("Duration") { item in
                    if let end = item.end {
                        Text(Format.duration(end.timeIntervalSince(item.start))).monospacedDigit()
                    } else {
                        Text("Now").foregroundStyle(.red)
                    }
                }
            }
        }
    }

    private static func label(_ device: DeviceUsage.Device) -> String {
        switch device {
        case .microphone: "Microphone in use"
        case .audioOutput: "Playing audio"
        case .camera: "Camera on"
        }
    }

    private static func icon(_ device: DeviceUsage.Device) -> String {
        switch device {
        case .microphone: "mic"
        case .audioOutput: "speaker.wave.2"
        case .camera: "video"
        }
    }
}
