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
        facts.isTranslocated = AppLocation.isTranslocated
        facts.networkObserver = NetworkObserverState(facts: networkExtension.facts, isInTheApplicationsFolder: facts.isInTheApplicationsFolder,
                                                     isTranslocated: facts.isTranslocated)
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

    func turnOnNetworkObserverAgain() {
        if networkExtension.facts.isSwitchedOffInSystemSettings {
            openNetworkExtensionSettings()
        } else {
            networkExtension.turnOnTheFilter()
        }
    }

    func startWatching() {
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
    }

    private func read() {
        let machine = MacEnvironment.read()
        var readings = readings
        readings.canReadKeyboardFocus = machine.canReadKeyboardFocus
        readings.canReadWhetherWindowsHideFromCapture = machine.canReadWhetherWindowsHideFromCapture
        readings.isVirtualMachine = machine.isVirtualMachine
        readings.notCoveredByTheMachine = (try? machine.notCoveredByTheMachine()) ?? []
        if readings != self.readings { self.readings = readings }
        networkExtension.read()
    }
}
