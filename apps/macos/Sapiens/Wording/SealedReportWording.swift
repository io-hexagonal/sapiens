// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct SealedReportWording {
    let invitation: Invitation

    var whoCanOpenIt: String {
        "The report is sealed so that only \(invitation.interviewer) can open it. You cannot read it, and a changed file does not open."
    }

    var whereItGoes: String {
        "Sending it opens an email to \(invitation.interviewerEmail), which you send yourself."
    }

    var whatToDoWithoutAnEmailDraft: String {
        "No email draft could be opened on this Mac. Attach the saved file to an email to \(invitation.interviewerEmail) yourself."
    }
}
