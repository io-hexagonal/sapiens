// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

final class Quitting {
    enum Reply: Equatable {
        case now, later
    }

    private let engine: SessionEngine
    private let sessionEndAsking: SessionEndAsking
    private let reportNotSavedAsking: ReportNotSavedAsking
    private let bringTheWindowForward: () -> Void

    init(engine: SessionEngine, sessionEndAsking: SessionEndAsking, reportNotSavedAsking: ReportNotSavedAsking,
         bringTheWindowForward: @escaping () -> Void) {
        self.engine = engine
        self.sessionEndAsking = sessionEndAsking
        self.reportNotSavedAsking = reportNotSavedAsking
        self.bringTheWindowForward = bringTheWindowForward
    }

    func reply(isTheMacLoggingOutOrShuttingDown: Bool, later: @escaping (_ quits: Bool) -> Void) -> Reply {
        switch WhatQuittingNeedsFirst(state: engine.state,
                                      holdsTheReportOfASessionThatIsNotSaved: engine.holdsTheReportOfASessionThatIsNotSaved,
                                      isTheMacLoggingOutOrShuttingDown: isTheMacLoggingOutOrShuttingDown) {
        case .nothing:
            return .now
        case .endingWithoutAsking:
            engine.endSession()
            return reply(isTheMacLoggingOutOrShuttingDown: isTheMacLoggingOutOrShuttingDown, later: later)
        case .askingWhetherToEndTheSession:
            bringTheWindowForward()
            sessionEndAsking.askToQuit { [weak self] isTheSessionEnded in
                guard isTheSessionEnded, let self else { return later(false) }
                if self.reply(isTheMacLoggingOutOrShuttingDown: isTheMacLoggingOutOrShuttingDown, later: later) == .now { later(true) }
            }
            return .later
        case .askingAboutTheReportThatIsNotSaved:
            bringTheWindowForward()
            reportNotSavedAsking.askToQuit(reply: later)
            return .later
        }
    }
}
