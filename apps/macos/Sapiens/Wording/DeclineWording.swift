// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum DeclineWording {
    static func advice(for invitation: Invitation) -> String {
        "Reply to \(invitation.interviewer) before the interview and say so. What happens instead is for \(invitation.company) to decide with you."
    }
}
