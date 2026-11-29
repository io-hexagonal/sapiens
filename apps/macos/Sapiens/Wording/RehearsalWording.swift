// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct RehearsalWording {
    private static let secondsInAMinute: TimeInterval = 60

    static func howMuchIsSeen(from startedAt: Date, to now: Date) -> String {
        let minutes = Int(now.timeIntervalSince(startedAt) / secondsInAMinute)
        let length = switch minutes {
        case ..<1: "less than a minute"
        case 1: "1 minute"
        default: "\(minutes) minutes"
        }
        return "From \(length) of your computer as it is now."
    }

    let invitation: Invitation?

    var policyLeadIn: String? {
        invitation.map { InvitationWording(invitation: $0).policyLeadIn }
    }

    var policy: String {
        policySentence.plain
    }

    var policySentence: EmphasisedSentence {
        guard let invitation else { return EmphasisedSentence("There was no invitation, so there is no policy to compare it with.") }
        let policy = InvitationWording.sentence(for: invitation.policy)
        switch invitation.level {
        case .full: return policy.followed(by: "Any AI service an app contacts during the session is in the report.")
        case .standard: return policy
        }
    }
}
