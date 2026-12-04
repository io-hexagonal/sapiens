// SPDX-License-Identifier: AGPL-3.0-only
use std::path::Path;

use sapiens_domain::{BlindSpot, Invitation, SessionSummary, UtcTimestamp};
use sapiens_ffi::documents::LinkRefusalReason;

use crate::report_wording::{observed_and_how_it_ended, EVERYTHING_WAS_COVERED, NOT_COVERED};
use crate::sealed_report::SealRefusal;
use crate::session::SessionRefusal;
use crate::utc_in_words::{hours_and_minutes, time_of_day};

pub const WORD_THAT_AGREES: &str = "yes";
pub const WORD_THAT_ENDS_THE_SESSION: &str = "end";
pub const WORD_THAT_GIVES_UP_THE_REPORT: &str = "discard";

pub const HOW_TO_OPEN_IT_WITH_A_LINK: &str =
    "Open Sapiens with your invitation link: sapiens-windows <the link you were sent>";
pub const THE_LINK_COULD_NOT_BE_OPENED: &str = "This link could not be opened.";
pub const NOTHING_WAS_OBSERVED: &str = "Nothing was observed.";
pub const YOU_DO_NOT_HAVE_TO_USE_SAPIENS: &str = "You do not have to use Sapiens.";
pub const EVERYTHING_IS_COVERED: &str = "Everything Sapiens observes is covered right now.";
pub const SOMETHING_IS_NOT_COVERED: &str =
    "Not covered right now. The report says what was not covered, and for how long.";
pub const THE_REPORT_WAS_NOT_SAVED: &str = "The report was not saved.";
pub const THE_SESSION_GOES_ON: &str = "The session goes on.";
pub const NO_OTHER_FOLDER_CAN_BE_ASKED_FOR: &str =
    "Sapiens can no longer read what you type, so it cannot ask for another folder.";

const OPEN_THE_WHOLE_LINK_AGAIN: &str = "Open the whole link from the message or calendar invite you were sent. If it \
                                         still does not open, ask the person who invited you to send it again.";
const ASK_FOR_A_NEW_INVITATION: &str = "Ask the person who invited you to make a new invitation and send it again.";

pub fn indented(line: &str) -> String {
    format!("  {line}")
}

pub fn what_is_wrong_with_the_link(reason: LinkRefusalReason) -> &'static str {
    match reason {
        LinkRefusalReason::Missing => "The link that opened Sapiens did not carry an invitation.",
        LinkRefusalReason::Unreadable => {
            "The invitation in this link could not be read. Part of the link may be missing or changed."
        }
        LinkRefusalReason::UnknownVersion => "This invitation was made for a different version of Sapiens.",
        LinkRefusalReason::Invalid => {
            "The invitation in this link does not follow the format Sapiens expects, so it was refused."
        }
    }
}

pub fn what_to_do_about_the_link(reason: LinkRefusalReason) -> &'static str {
    match reason {
        LinkRefusalReason::Missing | LinkRefusalReason::Unreadable => OPEN_THE_WHOLE_LINK_AGAIN,
        LinkRefusalReason::UnknownVersion | LinkRefusalReason::Invalid => ASK_FOR_A_NEW_INVITATION,
    }
}

pub fn the_link_is_refused(reason: LinkRefusalReason) -> String {
    format!(
        "{THE_LINK_COULD_NOT_BE_OPENED} {} {}",
        what_is_wrong_with_the_link(reason),
        what_to_do_about_the_link(reason)
    )
}

pub fn this_build_cannot_write_a_report(reason: &str) -> String {
    format!("This build of Sapiens cannot write a report, so no session was started. {reason}")
}

pub fn why_no_report_can_be_sealed(refusal: SealRefusal) -> &'static str {
    match refusal {
        SealRefusal::ReportKeyIsNoPointOnTheCurve => {
            "The invitation's report key is not a point on the curve, so no report can be sealed to it."
        }
        SealRefusal::ReportIsTooLongToState => "The report is too long for its length to be stated in the seal.",
        SealRefusal::CouldNotBeSealed => "The report could not be sealed.",
    }
}

pub fn why_the_session_left_no_report(refusal: &SessionRefusal) -> String {
    match refusal {
        SessionRefusal::NotBegun(reason) => format!("The session could not begin. {reason}"),
        SessionRefusal::NotConcluded(reason) => format!("The session ended without a report. {reason}"),
        SessionRefusal::ReportNotWritten(reason) => format!("The report could not be written. {reason}"),
    }
}

pub fn question_that_starts_the_session() -> String {
    format!("Type {WORD_THAT_AGREES} and press Enter to agree and start the session now, or anything else to leave: ")
}

pub fn the_session_is_running(ends_at: &UtcTimestamp) -> String {
    format!(
        "The session is running. It ends at {}, or when you type {WORD_THAT_ENDS_THE_SESSION} and press Enter.",
        time_of_day(ends_at)
    )
}

pub fn question_that_ends_the_session() -> String {
    format!(
        "End the session now? Type {WORD_THAT_ENDS_THE_SESSION} and press Enter to end it, or anything else to keep \
         the session."
    )
}

pub fn typing_can_no_longer_be_read(ends_at: &UtcTimestamp) -> String {
    format!(
        "Sapiens can no longer read what you type. The session ends at {}, or when you close this window.",
        time_of_day(ends_at)
    )
}

pub fn what_is_not_covered(not_covered: &[BlindSpot]) -> Vec<String> {
    if not_covered.is_empty() {
        return vec![EVERYTHING_IS_COVERED.to_string()];
    }
    std::iter::once(SOMETHING_IS_NOT_COVERED.to_string()).chain(blind_spots_one_a_line(not_covered)).collect()
}

pub fn the_session_has_ended(session: &SessionSummary) -> String {
    format!(
        "The session has ended. From {} to {} (UTC). {}",
        hours_and_minutes(&session.started_at),
        hours_and_minutes(&session.ended_at),
        observed_and_how_it_ended(session)
    )
}

pub fn what_was_not_covered(not_covered: &[BlindSpot]) -> Vec<String> {
    if not_covered.is_empty() {
        return vec![EVERYTHING_WAS_COVERED.to_string()];
    }
    std::iter::once(NOT_COVERED.to_string()).chain(blind_spots_one_a_line(not_covered)).collect()
}

fn blind_spots_one_a_line(not_covered: &[BlindSpot]) -> impl Iterator<Item = String> + '_ {
    not_covered.iter().map(|spot| indented(&format!("{}: {}", spot.what, spot.detail)))
}

pub fn it_could_not_be_saved_in(folder: &Path, reason: &str) -> String {
    format!("The report could not be saved in {}. {reason}", folder.display())
}

pub fn question_for_another_folder() -> String {
    format!(
        "Sapiens still holds the report. Type a folder to save it in and press Enter, or type \
         {WORD_THAT_GIVES_UP_THE_REPORT} and press Enter to give the report up: "
    )
}

pub fn saved_as(file: &Path) -> String {
    format!("Saved as {}", file.display())
}

pub fn a_draft_was_opened(invitation: &Invitation) -> String {
    format!(
        "An email to {} was opened. Attach the saved file to it, then press Send there.",
        invitation.interviewer_email().as_str()
    )
}
