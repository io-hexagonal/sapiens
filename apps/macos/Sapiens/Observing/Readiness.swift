// SPDX-License-Identifier: AGPL-3.0-only
import AppKit
import NetworkExtension
import Observation

@Observable
final class Readiness {
    private static let secondsBetweenReadings: TimeInterval = 1
    private static let changesThatAreReadAtOnce: [Notification.Name] = [
        NSApplication.didBecomeActiveNotification, NSApplication.didChangeScreenParametersNotification, .NEFilterConfigurationDidChange,
    ]

    private var readings = ReadinessFacts()

    @ObservationIgnored private let permissions: Permissions
    @ObservationIgnored private let networkExtension: NetworkExtensionSetup
    @ObservationIgnored private let networkObserverProbe = NetworkObserverProbe()
    @ObservationIgnored private var levelBeingGotReadyFor = ObservationLevel.standard
    @ObservationIgnored private var isLookingForAConnection = false
    @ObservationIgnored private var timer: Timer?
    @ObservationIgnored private var observers: [NSObjectProtocol] = []

    init(permissions: Permissions = Permissions(), networkExtension: NetworkExtensionSetup = NetworkExtensionSetup()) {
        self.permissions = permissions
        self.networkExtension = networkExtension
    }

    deinit {
        stopWatching()
    }

    var facts: ReadinessFacts {
        var facts = readings
        facts.isInTheApplicationsFolder = AppLocation.isInTheApplicationsFolder
        facts.isInAReadOnlyPlace = AppLocation.isInAReadOnlyPlace
        facts.networkObserver = NetworkObserverState(facts: networkExtension.facts, isInTheApplicationsFolder: facts.isInTheApplicationsFolder,
                                                     isInAReadOnlyPlace: facts.isInAReadOnlyPlace)
        return facts
    }

    func askForAccessibility() {
        permissions.askForAccessibility()
        readings.hasAskedForAccessibility = true
    }

    func askForScreenRecording() {
        permissions.askForScreenRecording()
        readings.hasAskedForScreenRecording = true
    }

    func setUpNetworkObserver() {
        networkExtension.setUp()
    }

    func openNetworkExtensionSettings() {
        SystemSettingsPanes.open(.networkExtensions)
    }

    func allowFiltering() {
        networkExtension.turnOnTheFilter()
    }

    func checkAgain() {
        read()
    }

    func startWatching(gettingReadyFor level: ObservationLevel) {
        levelBeingGotReadyFor = level
        guard timer == nil else { return }
        read()
        timer = Timer.repeating(every: Self.secondsBetweenReadings) { [weak self] in self?.read() }
        observers = Self.changesThatAreReadAtOnce.map { change in
            NotificationCenter.default.addObserver(forName: change, object: nil, queue: .main) { [weak self] _ in self?.read() }
        }
    }

    func stopWatching() {
        timer?.invalidate()
        timer = nil
        observers.forEach(NotificationCenter.default.removeObserver)
        observers = []
        lookForAConnection(while: false)
    }

    private func read() {
        let machine = MacEnvironment.read()
        var readings = readings
        readings.canReadKeyboardFocus = machine.canReadKeyboardFocus
        readings.canReadWhetherWindowsHideFromCapture = machine.canReadWhetherWindowsHideFromCapture
        readings.isVirtualMachine = machine.isVirtualMachine
        readings.notCoveredByTheMachine = (try? machine.notCoveredByTheMachine()) ?? []
        networkExtension.read()
        lookForAConnection(while: levelBeingGotReadyFor == .full && facts.networkObserver == .on)
        readings.hasSeenTheNetworkObserverAtWork = isLookingForAConnection && networkObserverProbe.hasSeenAConnection
        if readings != self.readings { self.readings = readings }
    }

    private func lookForAConnection(while isOn: Bool) {
        guard isOn != isLookingForAConnection else { return }
        isLookingForAConnection = isOn
        if isOn {
            networkObserverProbe.start()
        } else {
            networkObserverProbe.stop()
        }
    }
}
