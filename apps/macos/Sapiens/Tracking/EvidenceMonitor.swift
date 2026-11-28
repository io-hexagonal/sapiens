// SPDX-License-Identifier: AGPL-3.0-only
import AppKit
import Observation

@Observable
final class EvidenceMonitor: Collector {
    private(set) var apps: [AppEvidence] = []
    private(set) var notCovered: [BlindSpot] = []

    @ObservationIgnored private let activity: ActivityCollector
    @ObservationIgnored private let network: NetworkCollector
    @ObservationIgnored private let processes = ProcessSampler()
    @ObservationIgnored private let session = CoreSession()
    @ObservationIgnored private var timer: Timer?
    @ObservationIgnored private var connectionsSinceLastSnapshot: [String: ConnectionBurst] = [:]
    @ObservationIgnored private var lastCounters = InputCounters.read()
    @ObservationIgnored private var noteThatTheRulesWereRestarted: BlindSpot?

    init(activity: ActivityCollector, network: NetworkCollector) {
        self.activity = activity
        self.network = network
    }

    func start() {
        session.reset()
        noteThatTheRulesWereRestarted = nil
        processes.reset()
        connectionsSinceLastSnapshot = [:]
        lastCounters = InputCounters.read()
        network.onConnection = { [weak self] app, host in
            self?.connectionsSinceLastSnapshot[app, default: ConnectionBurst()].count += 1
            if !host.isEmpty { self?.connectionsSinceLastSnapshot[app]?.hosts.append(host) }
        }
        timer = Timer.repeating(every: 1) { [weak self] in self?.observeOneSecond() }
    }

    func stop() {
        timer?.invalidate()
        timer = nil
        network.onConnection = nil
        apps = []
        notCovered = []
    }

    private func observeOneSecond() {
        let snapshot = readSnapshot()
        do {
            let report = try answeringQuestionsAboutOrigins(in: session.observe(snapshot, context: readContext()))
            apps = report.apps
            notCovered = (noteThatTheRulesWereRestarted.map { [$0] } ?? []) + report.notCovered
        } catch {
            restartTheRulesAndSayWhatWasLost(after: error)
        }
    }

    private func answeringQuestionsAboutOrigins(in report: Report) throws -> Report {
        guard !report.wantsOrigin.isEmpty else { return report }
        let answers = report.wantsOrigin.map { ($0, processes.provenance(of: $0)) }
        let keepingTheFirstAnswerForNamesSwiftTreatsAsEqual = { (first: Provenance, _: Provenance) in first }
        return try session.learn(Dictionary(answers, uniquingKeysWith: keepingTheFirstAnswerForNamesSwiftTreatsAsEqual))
    }

    private func restartTheRulesAndSayWhatWasLost(after error: Error) {
        NSLog("Sapiens: evidence rules failed and were restarted: \(error)")
        session.reset()
        noteThatTheRulesWereRestarted = BlindSpot(
            what: "The evidence rules",
            detail: "Stopped at \(Format.time(Date())) and were restarted; what they had collected before then is lost. \(error)")
        apps = []
        notCovered = noteThatTheRulesWereRestarted.map { [$0] } ?? []
    }

    private func readSnapshot() -> SecondSnapshot {
        var snapshot = SecondSnapshot()
        snapshot.cpuByApp = processes.cpuPercentOfOneCoreByAppSinceLastCall().filter { $0.value.isExpressibleInJSON }
        snapshot.windows = WindowList.onScreen().filter { !$0.isMenuBarOrDock && $0.hasGeometryExpressibleInJSON }.map { window in
            WindowFact(app: appName(of: window), width: window.bounds.width, height: window.bounds.height,
                       alpha: window.alpha, isNormalLevel: window.isNormalLevel, isHiddenFromCapture: window.isHiddenFromCapture)
        }
        snapshot.offScreenHiddenApps = WindowList.hiddenFromCaptureOffScreen().map(appName)

        let counters = InputCounters.read()
        snapshot.input = counters.since(lastCounters)
        lastCounters = counters
        snapshot.focusedApp = activity.focusedPID.flatMap { processes.app(pid: $0) }

        let audio = MediaDeviceCollector.audioActivity()
        snapshot.playingApps = audio.playing
        snapshot.recordingApps = audio.recording

        snapshot.connections = connectionsSinceLastSnapshot
        connectionsSinceLastSnapshot = [:]
        snapshot.isNetworkVisible = network.state == .receivingReports
        snapshot.bundledApps = processes.bundledAppsSeenSoFar.sorted()
        return snapshot
    }

    private func readContext() -> SessionContext {
        SessionContext(canReadKeyboardFocus: AXIsProcessTrusted(),
                       displayCount: UInt32(NSScreen.screens.count),
                       isMirrored: CGDisplayIsInMirrorSet(CGMainDisplayID()) != 0,
                       isVirtualMachine: MacEnvironment.isVirtualMachine)
    }

    private func appName(of window: WindowList.Window) -> String {
        processes.app(pid: window.pid) ?? window.ownerName
    }
}

private extension BinaryFloatingPoint {
    var isExpressibleInJSON: Bool { isFinite }
}

private extension WindowList.Window {
    var hasGeometryExpressibleInJSON: Bool {
        bounds.width.isExpressibleInJSON && bounds.height.isExpressibleInJSON && alpha.isExpressibleInJSON
    }
}
