// SPDX-License-Identifier: AGPL-3.0-only
import AppKit
import Observation

/// Shows the evidence rules to the user interface.
///
/// The rules live in the core (`CoreSession`). Once a second, while clocked in, this class
/// reads the Mac through the adapters, describes what it saw in one `SecondSnapshot`, and
/// publishes the core's verdicts for SwiftUI. It decides nothing itself. Kept in memory only.
@Observable
final class EvidenceMonitor: Collector {
    /// Every app with its six surfaces and the combined verdict.
    private(set) var apps: [AppEvidence] = []
    /// Things about this Mac or this session that limit what the evidence can show.
    private(set) var notes: [String] = []

    @ObservationIgnored private let activity: ActivityCollector
    @ObservationIgnored private let network: NetworkCollector
    @ObservationIgnored private let processes = ProcessSampler()
    @ObservationIgnored private let session = CoreSession()
    @ObservationIgnored private var timer: Timer?
    @ObservationIgnored private var pendingConnections: [String: ConnectionBurst] = [:]
    @ObservationIgnored private var lastCounters = InputCounters.read()
    /// Set when the rules had to be restarted mid-session, and shown until clock-out.
    @ObservationIgnored private var restartNote: String?

    init(activity: ActivityCollector, network: NetworkCollector) {
        self.activity = activity
        self.network = network
    }

    func start() {
        session.reset()
        restartNote = nil
        processes.reset()
        pendingConnections = [:]
        lastCounters = InputCounters.read()
        network.onConnection = { [weak self] app, host in
            self?.pendingConnections[app, default: ConnectionBurst()].count += 1
            if !host.isEmpty { self?.pendingConnections[app]?.hosts.append(host) }
        }
        timer = Timer.repeating(every: 1) { [weak self] in self?.tick() }
    }

    func stop() {
        timer?.invalidate()
        timer = nil
        network.onConnection = nil
        apps = []
        notes = []
    }

    /// One second: read the Mac, ask the core, publish.
    private func tick() {
        let snapshot = readSnapshot()
        do {
            var report = try session.observe(snapshot, context: readContext())
            if !report.wantsOrigin.isEmpty {
                // The core asks where an app comes from only when a verdict depends on it, and one
                // answer for every app it lists settles the matter. Should two names differ only in
                // a way Swift treats as equal, the first answer stands for both.
                let answers = report.wantsOrigin.map { ($0, processes.provenance(of: $0)) }
                report = try session.learn(Dictionary(answers, uniquingKeysWith: { first, _ in first }))
            }
            apps = report.apps
            notes = (restartNote.map { [$0] } ?? []) + report.notes
        } catch {
            // The rules cannot go on from here. Start them afresh rather than leave the screen
            // frozen, and say plainly that what was collected so far is gone.
            NSLog("Sapiens: evidence rules failed and were restarted: \(error)")
            session.reset()
            restartNote = "The evidence rules stopped at \(Format.time(Date())) and were restarted; what they had collected before then is lost. \(error)"
            apps = []
            notes = restartNote.map { [$0] } ?? []
        }
    }

    private func readSnapshot() -> SecondSnapshot {
        var snapshot = SecondSnapshot()
        // The core takes numbers only; a reading that is not a number is no reading.
        snapshot.cpuByApp = processes.cpuByApp().filter { $0.value.isFinite }
        snapshot.windows = WindowList.onScreen().filter { !$0.isSystemChrome && $0.hasFiniteGeometry }.map { window in
            WindowFact(app: appName(of: window), width: window.bounds.width, height: window.bounds.height,
                       alpha: window.alpha, isNormalLevel: window.layer == 0, isHiddenFromCapture: window.isHiddenFromCapture)
        }
        snapshot.offScreenHiddenApps = WindowList.hiddenFromCaptureOffScreen().map(appName)

        let counters = InputCounters.read()
        snapshot.input = counters.since(lastCounters)
        lastCounters = counters
        snapshot.focusedApp = activity.focusedPID.flatMap { processes.app(pid: $0) }

        let audio = MediaDeviceCollector.audioActivity()
        snapshot.playingApps = audio.playing
        snapshot.recordingApps = audio.recording

        snapshot.connections = pendingConnections
        pendingConnections = [:]
        snapshot.isNetworkVisible = network.state == .receiving
        // Read last, so it includes every app the lookups above came across.
        snapshot.bundledApps = processes.bundledApps.sorted()
        return snapshot
    }

    private func readContext() -> SessionContext {
        // Keyboard focus moving between processes is read through Accessibility.
        SessionContext(canReadKeyboardFocus: AXIsProcessTrusted(),
                       displayCount: UInt32(NSScreen.screens.count),
                       isMirrored: CGDisplayIsInMirrorSet(CGMainDisplayID()) != 0,
                       isVirtualMachine: MacEnvironment.isVirtualMachine)
    }

    private func appName(of window: WindowList.Window) -> String {
        processes.app(pid: window.pid) ?? window.ownerName
    }
}

private extension WindowList.Window {
    /// The core takes numbers only, so a window with a size or opacity that is not a number is left out.
    var hasFiniteGeometry: Bool {
        bounds.width.isFinite && bounds.height.isFinite && alpha.isFinite
    }
}
