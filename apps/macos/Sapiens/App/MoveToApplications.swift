// SPDX-License-Identifier: AGPL-3.0-only
import Foundation
import Observation

@Observable
final class MoveToApplications {
    struct Version: Equatable {
        let short: String?
        let build: String?
    }

    struct Replacement: Equatable {
        let versionInApplications: Version
        let versionOfThisCopy: Version
    }

    enum Failure: Equatable {
        case notPermitted(reason: String)
        case notCopied(reason: String)
    }

    enum Progress: Equatable {
        case notStarted
        case confirmingReplacement(Replacement)
        case moving
        case failed(Failure)
        case movedButNotReopened
    }

    private(set) var progress = Progress.notStarted

    @ObservationIgnored private var planAwaitingConfirmation: ApplicationsFolderCopy.Plan?

    @ObservationIgnored private let copy: ApplicationsFolderCopy
    @ObservationIgnored private let app: URL
    @ObservationIgnored private let name: String
    @ObservationIgnored private let reopen: (URL) -> Bool
    @ObservationIgnored private let quit: () -> Void
    @ObservationIgnored private let inTheBackground: (@escaping () -> Void) -> Void
    @ObservationIgnored private let backOnTheMainQueue: (@escaping () -> Void) -> Void

    init(copy: ApplicationsFolderCopy, app: URL, name: String, reopen: @escaping (URL) -> Bool, quit: @escaping () -> Void,
         inTheBackground: @escaping (@escaping () -> Void) -> Void = { DispatchQueue.global(qos: .userInitiated).async(execute: $0) },
         backOnTheMainQueue: @escaping (@escaping () -> Void) -> Void = { DispatchQueue.main.async(execute: $0) }) {
        self.copy = copy
        self.app = app
        self.name = name
        self.reopen = reopen
        self.quit = quit
        self.inTheBackground = inTheBackground
        self.backOnTheMainQueue = backOnTheMainQueue
    }

    var isConfirmingReplacement: Bool {
        get {
            if case .confirmingReplacement = progress { true } else { false }
        }
        set {
            guard !newValue, isConfirmingReplacement else { return }
            planAwaitingConfirmation = nil
            progress = .notStarted
        }
    }

    func start() {
        guard progress != .moving, let plan = copy.plan(for: app, named: name) else { return }
        if let replaced = plan.replacedVersion {
            planAwaitingConfirmation = plan
            progress = .confirmingReplacement(Replacement(versionInApplications: Self.published(replaced),
                                                          versionOfThisCopy: Self.published(plan.sourceVersion)))
        } else {
            move(plan)
        }
    }

    func replaceTheOtherCopy() {
        guard isConfirmingReplacement, let plan = planAwaitingConfirmation else { return }
        planAwaitingConfirmation = nil
        move(plan)
    }

    func keepTheOtherCopy() {
        isConfirmingReplacement = false
    }

    private func move(_ plan: ApplicationsFolderCopy.Plan) {
        progress = .moving
        inTheBackground { [copy, backOnTheMainQueue] in
            let failure: ApplicationsFolderCopy.Failure?
            do {
                try copy.copy(plan)
                failure = nil
            } catch {
                failure = error as? ApplicationsFolderCopy.Failure ?? .notCopied(reason: "\(error)")
            }
            backOnTheMainQueue { [weak self] in self?.finish(plan, failure: failure) }
        }
    }

    private func finish(_ plan: ApplicationsFolderCopy.Plan, failure: ApplicationsFolderCopy.Failure?) {
        if let failure {
            progress = .failed(Self.published(failure))
        } else if reopen(plan.destination) {
            quit()
        } else {
            progress = .movedButNotReopened
        }
    }

    private static func published(_ version: ApplicationsFolderCopy.Version) -> Version {
        Version(short: version.short, build: version.build)
    }

    private static func published(_ failure: ApplicationsFolderCopy.Failure) -> Failure {
        switch failure {
        case .notPermitted(let reason): .notPermitted(reason: reason)
        case .notCopied(let reason): .notCopied(reason: reason)
        }
    }
}
