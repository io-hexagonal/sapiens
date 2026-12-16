// SPDX-License-Identifier: AGPL-3.0-only
import Foundation
import Observation

@Observable
final class Removal {
    enum Copy: Equatable {
        case notKept, kept, notMade(reason: String)
    }

    enum Leftover: Equatable {
        case networkObserver(reason: String)
        case applicationSupportFolder(reason: String)
        case app(reason: String)

        var reason: String {
            switch self {
            case .networkObserver(let reason), .applicationSupportFolder(let reason), .app(let reason): reason
            }
        }
    }

    struct Progress: Equatable {
        var hasReports = false
        var hasTheNetworkObserver = false
        var isTheNetworkObserverOutOfReach = false
        var copy = Copy.notKept
        var isUnderway = false
        var whatStayed: [Leftover] = []

        var canBeTriedAgain: Bool {
            whatStayed.contains { leftover in
                switch leftover {
                case .networkObserver, .applicationSupportFolder: true
                case .app: false
                }
            }
        }
    }

    var isAsked = false
    private(set) var progress = Progress()

    @ObservationIgnored private let reports: ReportFiles
    @ObservationIgnored private let applicationSupportFolder: URL
    @ObservationIgnored private let networkObserver: () -> NetworkObserverState
    @ObservationIgnored private let mac: RemovalSteps
    @ObservationIgnored private let afterSeconds: (TimeInterval, @escaping () -> Void) -> Void
    @ObservationIgnored private var timesTheNetworkObserverWasAskedToGo = 0

    static let longestSecondsToWaitForMacOSToTakeTheNetworkObserverOff: TimeInterval = 180
    static let macOSDidNotAnswer = "macOS did not answer in time. It may still be asking for your password or your approval."

    init(applicationSupportFolder: URL, networkObserver: @escaping () -> NetworkObserverState, mac: RemovalSteps,
         afterSeconds: @escaping (TimeInterval, @escaping () -> Void) -> Void = { seconds, work in
             DispatchQueue.main.asyncAfter(deadline: .now() + seconds, execute: work)
         }) {
        reports = ReportFiles(folder: applicationSupportFolder)
        self.applicationSupportFolder = applicationSupportFolder
        self.networkObserver = networkObserver
        self.mac = mac
        self.afterSeconds = afterSeconds
    }

    func ask() {
        let networkObserver = networkObserver()
        progress = Progress(hasReports: reports.hasAny, hasTheNetworkObserver: Self.isInstalled(networkObserver),
                            isTheNetworkObserverOutOfReach: Self.isOutOfReach(networkObserver))
        isAsked = true
    }

    func keepACopy(to folder: URL) {
        do {
            try reports.copyAll(to: folder)
            progress.copy = .kept
        } catch {
            progress.copy = .notMade(reason: error.localizedDescription)
        }
    }

    func removeEverything() {
        guard !progress.isUnderway else { return }
        progress.isUnderway = true
        progress.whatStayed = []
        removeTheNetworkObserverIfItIsThere { [self] failure in
            if let failure { return stop(leaving: .networkObserver(reason: failure)) }
            if let failure = removeTheApplicationSupportFolder() { return stop(leaving: .applicationSupportFolder(reason: failure)) }
            mac.moveTheAppToTheBin { [self] failure in
                if let failure { return stop(leaving: .app(reason: failure)) }
                progress.isUnderway = false
                mac.quit()
            }
        }
    }

    private func stop(leaving leftover: Leftover) {
        progress.whatStayed = [leftover]
        progress.isUnderway = false
    }

    private func removeTheNetworkObserverIfItIsThere(then whenDone: @escaping (_ failure: String?) -> Void) {
        guard progress.hasTheNetworkObserver else { return whenDone(nil) }
        timesTheNetworkObserverWasAskedToGo += 1
        let thisTime = timesTheNetworkObserverWasAskedToGo
        var isAnswered = false
        let answerOnce = { [self] (failure: String?) in
            guard !isAnswered, thisTime == timesTheNetworkObserverWasAskedToGo else { return }
            isAnswered = true
            if failure == nil { progress.hasTheNetworkObserver = false }
            whenDone(failure)
        }
        mac.removeTheNetworkObserver(then: answerOnce)
        afterSeconds(Self.longestSecondsToWaitForMacOSToTakeTheNetworkObserverOff) { answerOnce(Self.macOSDidNotAnswer) }
    }

    private func removeTheApplicationSupportFolder() -> String? {
        guard FileManager.default.fileExists(atPath: applicationSupportFolder.path) else { return nil }
        do {
            try FileManager.default.removeItem(at: applicationSupportFolder)
            return nil
        } catch {
            return error.localizedDescription
        }
    }

    private static func isOutOfReach(_ networkObserver: NetworkObserverState) -> Bool {
        switch networkObserver {
        case .cannotBeSetUp(.notInApplications), .cannotBeSetUp(.inAReadOnlyPlace): true
        default: false
        }
    }

    private static func isInstalled(_ networkObserver: NetworkObserverState) -> Bool {
        switch networkObserver {
        case .notSetUp, .cannotBeSetUp(.notInThisBuild), .cannotBeSetUp(.notInApplications), .cannotBeSetUp(.inAReadOnlyPlace),
             .cannotBeSetUp(.notPermittedOnThisMac): false
        case .checking, .awaitingApproval, .awaitingFilterConsent, .on, .extensionSwitchedOff, .filterSwitchedOff, .refused, .awaitingRestart,
             .cannotBeSetUp(.unexpected): true
        }
    }
}
