// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_domain::{duration_in_words, EndedBy, Invitation, SessionSummary};

pub const EVERYTHING_WAS_COVERED: &str = "Everything was covered.";
pub const NOT_COVERED: &str = "Not covered";

pub fn how_it_ended(ended_by: EndedBy) -> &'static str {
    match ended_by {
        EndedBy::Schedule => "It ended on schedule.",
        EndedBy::Candidate => "You ended it.",
    }
}

pub fn observed_and_how_it_ended(session: &SessionSummary) -> String {
    let seconds_covered = u32::try_from(session.seconds_covered).unwrap_or(u32::MAX);
    format!("{} observed. {}", duration_in_words(seconds_covered), how_it_ended(session.ended_by))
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
