// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum RehearsalPlacement {
    static func of(_ finding: SessionFinding, under invitation: Invitation?) -> String? {
        guard let invitation else { return nil }
        if finding.isWithinPolicy { return "This would be within \(invitation.company)'s policy." }
        switch finding.level {
        case .aiUse:
            return "This would be outside \(invitation.company)'s policy. You may want to turn it off, or tell \(invitation.interviewer) beforehand."
        case .suspected, .hiddenAssistant:
            return "A tool kept out of sight is never within a policy."
        }
    }
}
