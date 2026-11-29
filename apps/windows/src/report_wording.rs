// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_domain::{EndedBy, Invitation};

pub fn how_it_ended(ended_by: EndedBy) -> &'static str {
    match ended_by {
        EndedBy::Schedule => "It ended on schedule.",
        EndedBy::Candidate => "You ended it.",
    }
}

pub fn who_can_open_it(invitation: &Invitation) -> String {
    format!(
        "The report is sealed so that only {} can open it. You cannot read it, and a changed file does not open.",
        invitation.interviewer()
    )
}

pub fn how_to_send_it_by_hand(invitation: &Invitation) -> String {
    format!("Attach the saved file to an email to {} yourself.", invitation.interviewer_email().as_str())
}
