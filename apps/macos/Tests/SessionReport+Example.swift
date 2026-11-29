// SPDX-License-Identifier: AGPL-3.0-only
extension SessionReport {
    static func example(title: String = "Interview", startedAt: String = "2026-12-04T10:02:11Z", isRehearsal: Bool = false) -> SessionReport {
        SessionReport(version: 3, invitation: .example(title: title),
                      session: SessionSummary(startedAt: startedAt, endedAt: startedAt, endedBy: .candidate, isRehearsal: isRehearsal,
                                              secondsCovered: 0),
                      writtenBy: .example, notCovered: [], apps: [], cameraAndMicrophone: CameraAndMicrophone(cameras: [], soundInputs: [], programsByName: [], finding: nil),
                      partsOfTheOperatingSystemLeftOut: 0, timeline: [])
    }
}
