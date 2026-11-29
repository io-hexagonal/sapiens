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
        var copy = Copy.notKept
        var isUnderway = false
        var whatStayed: [Leftover] = []
    }

    var isAsked = false
    private(set) var progress = Progress()

    @ObservationIgnored private let reports: ReportFiles
    @ObservationIgnored private let applicationSupportFolder: URL
    @ObservationIgnored private let networkObserver: () -> NetworkObserverState
    @ObservationIgnored private let mac: RemovingFromTheMac

    init(applicationSupportFolder: URL, networkObserver: @escaping () -> NetworkObserverState, mac: RemovingFromTheMac) {
        reports = ReportFiles(folder: applicationSupportFolder)
        self.applicationSupportFolder = applicationSupportFolder
        self.networkObserver = networkObserver
        self.mac = mac
    }

    func ask() {
        progress = Progress(hasReports: reports.hasAny, hasTheNetworkObserver: Self.isInstalled(networkObserver()))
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
        progress.isUnderway = true
        progress.whatStayed = []
        removeTheNetworkObserverIfItIsThere { [self] in
            removeTheApplicationSupportFolder()
            mac.moveTheAppToTheBin { [self] failure in
                if let failure { progress.whatStayed.append(.app(reason: failure)) }
                progress.isUnderway = false
                if progress.whatStayed.isEmpty { mac.quit() }
            }
        }
    }

    private func removeTheNetworkObserverIfItIsThere(then whenDone: @escaping () -> Void) {
        guard progress.hasTheNetworkObserver else { return whenDone() }
        mac.removeTheNetworkObserver { [self] failure in
            if let failure { progress.whatStayed.append(.networkObserver(reason: failure)) }
            whenDone()
        }
    }

    private func removeTheApplicationSupportFolder() {
        guard FileManager.default.fileExists(atPath: applicationSupportFolder.path) else { return }
        do {
            try FileManager.default.removeItem(at: applicationSupportFolder)
        } catch {
            progress.whatStayed.append(.applicationSupportFolder(reason: error.localizedDescription))
        }
    }

    private static func isInstalled(_ networkObserver: NetworkObserverState) -> Bool {
        switch networkObserver {
        case .notSetUp, .cannotBeSetUp: false
        case .checking, .awaitingApproval, .awaitingFilterConsent, .on, .extensionSwitchedOff, .filterSwitchedOff, .refused, .awaitingRestart: true
        }
    }
}
