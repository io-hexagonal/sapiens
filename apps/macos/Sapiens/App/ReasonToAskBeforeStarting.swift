// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum ReasonToAskBeforeStarting: Equatable {
    case theInterviewIsFarAhead
    case theNetworkObserverIsNotOn
    case theInterviewIsFarAheadAndTheNetworkObserverIsNotOn

    private static let mostSecondsBeforeTheInterviewToStartWithoutAsking: TimeInterval = 60 * 60

    static func aSession(of invitation: Invitation, at now: Date, networkObserver: NetworkObserverState) -> ReasonToAskBeforeStarting? {
        switch (isFarAhead(theInterviewOf: invitation, at: now), isWithoutTheNetworkObserver(at: invitation.level, networkObserver)) {
        case (false, false): nil
        case (false, true): .theNetworkObserverIsNotOn
        case (true, false): .theInterviewIsFarAhead
        case (true, true): .theInterviewIsFarAheadAndTheNetworkObserverIsNotOn
        }
    }

    static func isFarAhead(theInterviewOf invitation: Invitation, at now: Date) -> Bool {
        guard let start = invitation.startsAtDate else { return false }
        return start.timeIntervalSince(now) > mostSecondsBeforeTheInterviewToStartWithoutAsking
    }

    static func isWithoutTheNetworkObserver(at level: ObservationLevel, _ networkObserver: NetworkObserverState) -> Bool {
        level == .full && networkObserver.waitsForTheCandidate
    }
}
