// SPDX-License-Identifier: AGPL-3.0-only
import Foundation
import Observation

@Observable
final class EvidenceMonitor: Collector {
    private(set) var apps: [AppEvidence] = []
    private(set) var notCovered: [BlindSpot] = []

    @ObservationIgnored private let activity: ActivityCollector
    @ObservationIgnored private let network: NetworkCollector
    @ObservationIgnored private let processes = ProcessSampler()
    @ObservationIgnored private let session: CoreSession
    @ObservationIgnored private var timer: Timer?
    @ObservationIgnored private var lastCounters = InputCounters.read()
    @ObservationIgnored private var noteThatTheRulesWereRestarted: BlindSpot?

    init(session: CoreSession, activity: ActivityCollector, network: NetworkCollector) {
        self.session = session
        self.activity = activity
        self.network = network
    }

    func start() {
        noteThatTheRulesWereRestarted = nil
        processes.reset()
        lastCounters = InputCounters.read()
        timer = Timer.repeating(every: 1) { [weak self] in self?.observeOneSecond() }
    }

    func stop() {
        timer?.invalidate()
        timer = nil
        apps = []
        notCovered = []
    }

    private func observeOneSecond() {
        let snapshot = readSnapshot()
        do {
            let report = try answeringQuestionsAboutOrigins(in: session.observe(snapshot, context: MacEnvironment.sessionContext()))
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
        snapshot.windows = WindowList.onScreen().filter { !$0.isMenuBarOrDock }.map { window in
            WindowFact(app: appName(of: window), width: window.bounds.width, height: window.bounds.height,
                       alpha: window.alpha, isNormalLevel: window.isNormalLevel, isHiddenFromCapture: window.isHiddenFromCapture)
        }.filter(\.isExpressibleInJSON)
        snapshot.offScreenHiddenApps = WindowList.hiddenFromCaptureOffScreen().map(appName)

        let counters = InputCounters.read()
        snapshot.input = counters.since(lastCounters)
        lastCounters = counters
        snapshot.focusedApp = activity.focusedPID.flatMap { processes.app(pid: $0) }

        let audio = MediaDeviceCollector.audioActivity()
        snapshot.playingApps = audio.playing
        snapshot.recordingApps = audio.recording

        snapshot.connections = network.drainConnections()
        snapshot.isNetworkVisible = network.state == .receivingReports
        snapshot.bundledApps = processes.bundledAppsSeenSoFar.sorted()
        return snapshot
    }

    private func appName(of window: WindowList.Window) -> String {
        processes.app(pid: window.pid) ?? window.ownerName
    }
}
