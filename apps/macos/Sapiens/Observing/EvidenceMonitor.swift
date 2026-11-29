// SPDX-License-Identifier: AGPL-3.0-only
import Foundation
import Observation

@Observable
final class EvidenceMonitor {
    private(set) var coverage = LiveCoverage()

    @ObservationIgnored private let focus: FocusCollector
    @ObservationIgnored private let network: NetworkCollector
    @ObservationIgnored private let processes = ProcessSampler()
    @ObservationIgnored private let session: CoreSession
    @ObservationIgnored private var timer: Timer?
    @ObservationIgnored private var lastTotals = InputTotals.read()

    init(session: CoreSession, focus: FocusCollector, network: NetworkCollector) {
        self.session = session
        self.focus = focus
        self.network = network
    }

    func start() {
        coverage.forgetTheFirstSecond()
        processes.reset()
        lastTotals = InputTotals.read()
        timer = Timer.repeating(every: 1) { [weak self] in self?.observeOneSecond() }
    }

    func stop() {
        timer?.invalidate()
        timer = nil
        coverage.forgetWhatIsNotCoveredNow()
    }

    private func observeOneSecond() {
        let audio = AudioActivity.read()
        let devices = CameraAndMicrophoneDevices.read(audio: audio)
        let snapshot = readSnapshot(audio: audio, devices: devices)
        do {
            let evidence = try session.learnOrigins(wantedIn: session.observe(snapshot, environment: MacEnvironment.read(devices: devices)),
                                                    from: processes.origin(of:))
            coverage.record(notCoveredThisSecond: evidence.notCovered)
        } catch {
            NSLog("Sapiens: the evidence rules failed and were restarted: \(error)")
            session.restartRules()
        }
    }

    func answerWhatTheRulesAskAboutOrigins() throws -> Bool {
        try session.learnTheOriginsWantedNow(from: processes.origin(of:))
    }

    private func readSnapshot(audio: AudioActivity.Reading, devices: CameraAndMicrophoneDevices.Reading) -> SecondSnapshot {
        var snapshot = SecondSnapshot(isNetworkVisible: network.isReceivingReports)
        snapshot.cpuByApp = processes.cpuPercentOfOneCoreByAppSinceLastCall().filter { $0.value.isExpressibleInJSON }
        snapshot.windows = WindowList.onScreenWithoutTheMenuBarAndDock().map { window in
            WindowFact(app: appName(of: window), width: window.bounds.width, height: window.bounds.height,
                       alpha: window.alpha, isNormalLevel: window.isNormalLevel, isHiddenFromCapture: window.isHiddenFromCapture)
        }.filter(\.isExpressibleInJSON)
        snapshot.appsOfOffScreenWindowsHiddenFromCapture = WindowList.offScreenHiddenFromCapture().map(appName)

        let totals = InputTotals.read()
        snapshot.input = totals.since(lastTotals)
        lastTotals = totals
        snapshot.focusedApp = focus.focusedPID.flatMap { processes.app(pid: $0) }
        snapshot.secondsSinceTheLastInput = focus.secondsSinceTheLastInput

        snapshot.playingApps = audio.playing
        snapshot.microphoneApps = audio.usingMicrophone
        snapshot.microphoneDevices = devices.microphoneDevices ?? []
        snapshot.cameras = devices.cameras ?? []

        snapshot.connections = network.drainConnections()
        return snapshot
    }

    private func appName(of window: WindowList.Window) -> String {
        processes.app(pid: window.pid) ?? window.ownerName
    }
}
