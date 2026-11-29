// SPDX-License-Identifier: AGPL-3.0-only
import Foundation
import Observation

@Observable
final class MoveToApplications {
    enum Progress: Equatable {
        case notStarted
        case confirmingReplacement(ApplicationsFolderCopy.Plan)
        case moving
        case failed(ApplicationsFolderCopy.Failure)
        case movedButNotReopened
    }

    private(set) var progress = Progress.notStarted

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
            if !newValue, isConfirmingReplacement { progress = .notStarted }
        }
    }

    func start() {
        guard progress != .moving, let plan = copy.plan(for: app, named: name) else { return }
        if plan.replacesAnotherCopy {
            progress = .confirmingReplacement(plan)
        } else {
            move(plan)
        }
    }

    func replaceTheOtherCopy() {
        guard case .confirmingReplacement(let plan) = progress else { return }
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
            progress = .failed(failure)
        } else if reopen(plan.destination) {
            quit()
        } else {
            progress = .movedButNotReopened
        }
    }
}
