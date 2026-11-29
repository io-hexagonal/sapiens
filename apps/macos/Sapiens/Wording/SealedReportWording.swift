// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct SealedReportWording {
    let invitation: Invitation

    var whoCanOpenIt: String {
        "The report is sealed so that only \(invitation.interviewer) can open it. You cannot read it, and a changed file does not open."
    }

    func howItIsSent(_ sending: ReportSending) -> String {
        switch sending {
        case .notAskedFor:
            "Send the report opens an email to \(invitation.interviewerEmail) with the report attached. You press Send there."
        case .draftOpened:
            "An email to \(invitation.interviewerEmail) was opened with the report attached. It is sent when you press Send there."
        case .noDraftOnThisMac:
            "No email draft could be opened on this Mac."
        }
    }

    func howToSendItByHand(_ sending: ReportSending) -> String {
        switch sending {
        case .notAskedFor, .draftOpened: "Or attach the saved file to an email to that address yourself."
        case .noDraftOnThisMac: "Attach the saved file to an email to \(invitation.interviewerEmail) yourself."
        }
    }
}
