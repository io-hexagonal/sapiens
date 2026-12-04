// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum WhatQuittingNeedsFirst: Equatable {
    case nothing
    case askingWhetherToEndTheSession
    case endingWithoutAsking
    case askingAboutTheReportThatIsNotSaved

    init(state: SessionState, holdsTheReportOfASessionThatIsNotSaved: Bool, isTheMacLoggingOutOrShuttingDown: Bool) {
        switch state {
        case .inSession:
            self = isTheMacLoggingOutOrShuttingDown ? .endingWithoutAsking : .askingWhetherToEndTheSession
        case .rehearsing:
            self = .endingWithoutAsking
        case .finished:
            self = holdsTheReportOfASessionThatIsNotSaved ? .askingAboutTheReportThatIsNotSaved : .nothing
        case .noInvitation, .invited, .gettingReady, .linkRefused:
            self = .nothing
        }
    }
}
