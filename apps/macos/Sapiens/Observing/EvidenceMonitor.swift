// SPDX-License-Identifier: AGPL-3.0-only
import Foundation
import Observation

@Observable
final class EvidenceMonitor {
    private static let secondsBetweenObservations: TimeInterval = 1

    private(set) var coverage = LiveCoverage()

    @ObservationIgnored private let focus: FocusCollector
    @ObservationIgnored private let network: NetworkCollector
    @ObservationIgnored private let processes = ProcessSampler()
    @ObservationIgnored private let session: CoreSession
    @ObservationIgnored private var timer: Timer?
    @ObservationIgnored private var lastTotals = InputTotals.read()
    @ObservationIgnored private var secondsNotObserved = SecondsNotObserved(sinceObservingBeganAtSecondsOnTheClock: 0)
    @ObservationIgnored private let secondsOnAClockThatIsNeverSetBack: () -> TimeInterval

    init(session: CoreSession, focus: FocusCollector, network: NetworkCollector,
         secondsOnAClockThatIsNeverSetBack: @escaping () -> TimeInterval = ClockThatIsNeverSetBack.secondsCountedWhileTheMacSleepsToo) {
        self.session = session
        self.focus = focus
        self.network = network
        self.secondsOnAClockThatIsNeverSetBack = secondsOnAClockThatIsNeverSetBack
    }

    func start() {
        coverage.forgetTheFirstSecond()
        processes.reset()
        lastTotals = InputTotals.read()
        secondsNotObserved = SecondsNotObserved(sinceObservingBeganAtSecondsOnTheClock: secondsOnAClockThatIsNeverSetBack())
        timer = Timer.repeating(every: Self.secondsBetweenObservations) { [weak self] in self?.observeOneSecond() }
    }

    func stop() {
        timer?.invalidate()
        timer = nil
        coverage.forgetWhatIsNotCoveredNow()
    }

    private func observeOneSecond() {
        let secondsOnTheClock = secondsOnAClockThatIsNeverSetBack()
        let audio = AudioActivity.read(naming: processes.app(pid:))
        let devices = CamerasAndSoundInputs.read(audio: audio)
        var snapshot = readSnapshot(audio: audio, devices: devices)
        let secondsNotObservedBeforeIt = secondsNotObserved.beforeASecondObserved(atSecondsOnTheClock: secondsOnTheClock)
        snapshot.secondsNotObservedBeforeThisOne = secondsNotObservedBeforeIt
        let shown: CoreSession.CoverageAndOriginsWanted
        do {
            shown = try session.show(snapshot, environment: EnvironmentOfThisMac.read(devices: devices.whatCanBeRead))
        } catch {
            secondsNotObserved.theSecondWasNotShown(secondsNotObservedBeforeIt: secondsNotObservedBeforeIt)
            NSLog("Sapiens: a second could not be shown to the evidence rules: \(error)")
            return
        }
        do {
            coverage.record(notCoveredThisSecond: try session.whatIsNotCovered(after: shown, learningOriginsFrom: processes.origin(of:)))
        } catch {
            coverage.record(notCoveredThisSecond: shown.notCovered)
            NSLog("Sapiens: the origins the evidence rules asked for could not be given: \(error)")
        }
    }

    func answerWhatTheRulesAskAboutOrigins() throws -> Bool {
        try session.learnTheOriginsWantedNow(from: processes.origin(of:))
    }

    private func readSnapshot(audio: AudioActivity, devices: CamerasAndSoundInputs.Reading) -> SecondSnapshot {
        var snapshot = SecondSnapshot(isNetworkVisible: network.isReceivingReports)
        snapshot.cpuByApp = processes.cpuPercentOfOneCoreByAppSinceLastCall().filter { $0.value.isExpressibleInJSON }
        snapshot.windows = WindowList.onScreenWithoutTheMenuBarAndDock().compactMap { window in
            processes.app(pid: window.pid).map { app in
                WindowFact(app: app, width: window.bounds.width, height: window.bounds.height,
                           alpha: window.alpha, isNormalLevel: window.isNormalLevel, isHiddenFromCapture: window.isHiddenFromCapture)
            }
        }.filter(\.isExpressibleInJSON)
        snapshot.appsOfOffScreenWindowsHiddenFromCapture = WindowList.offScreenHiddenFromCapture().compactMap { processes.app(pid: $0.pid) }

        let totals = InputTotals.read()
        snapshot.input = totals.since(lastTotals)
        lastTotals = totals
        snapshot.focusedApp = focus.focusedPID.flatMap { processes.app(pid: $0) }
        snapshot.secondsSinceTheLastInput = focus.secondsSinceTheLastInput

        snapshot.playingApps = audio.playing
        snapshot.microphoneApps = audio.usingMicrophone
        snapshot.soundInputs = devices.soundInputs ?? []
        snapshot.cameras = devices.cameras ?? []

        let connections = network.drainConnections()
        snapshot.connections = connections.byApp
        snapshot.connectionsOfProgramsThatCouldNotBeNamed = connections.ofProgramsThatCouldNotBeNamed
        return snapshot
    }
}
