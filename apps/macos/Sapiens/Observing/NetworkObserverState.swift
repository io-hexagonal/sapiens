// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum NetworkObserverObstacle: Equatable {
    case notInApplications, translocated, notPermittedOnThisMac
    case unexpected(code: Int)
}

enum NetworkObserverState: Equatable {
    case checking, notSetUp, awaitingApproval, awaitingFilterConsent, on, switchedOff, refused, awaitingRestart
    case cannotBeSetUp(NetworkObserverObstacle)
}
