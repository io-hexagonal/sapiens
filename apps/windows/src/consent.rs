// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_domain::{Invitation, Policy};

use crate::utc_in_words::time_and_day;

pub const WHAT_IS_OBSERVED: [&str; 4] = [
    "Which apps are running and in use",
    "Windows that hide from screen sharing",
    "Which apps use the microphone",
    "How much you type and click, as counts",
];

pub const WHAT_IS_NEVER_READ: [&str; 5] = [
    "Your screen, or anything in a window",
    "What you type or say",
    "Your camera's picture or your microphone's sound",
    "Window titles or web addresses",
    "Anything outside the session",
];

pub const CONNECTIONS_ARE_NOT_OBSERVED_ON_WINDOWS: &str =
    "On Windows, Sapiens does not observe connections yet, at any level. The report says so.";

pub const CAMERAS_AND_SOUND_INPUTS_ARE_NOT_READ_ON_WINDOWS: &str =
    "On Windows, Sapiens does not read camera and microphone devices yet. The report says so.";

pub fn policy_in_words(policy: Policy) -> &'static str {
    match policy {
        Policy::NotAllowed => "AI tools are not allowed.",
        Policy::AllowedIfDisclosed => "AI tools are allowed if they are disclosed.",
        Policy::Allowed => "AI tools are allowed.",
    }
}

pub fn how_the_report_travels(invitation: &Invitation) -> String {
    format!(
        "When the session ends, Sapiens saves a report as a file on your computer, sealed so that only {} can open it. \
         You send it yourself, in an email Sapiens drafts for you. Nothing is sent while the session runs.",
        invitation.interviewer()
    )
}

pub fn how_to_decline(invitation: &Invitation) -> String {
    format!(
        "Reply to {} before the interview and say so. What happens instead is for {} to decide with you.",
        invitation.interviewer(),
        invitation.company()
    )
}

pub fn what_the_candidate_agrees_to(invitation: &Invitation) -> String {
    let as_a_list = |items: &[&str]| items.iter().map(|item| format!("  - {item}")).collect::<Vec<String>>().join("\n");
    [
        format!("{} at {} is asking you to run Sapiens.", invitation.interviewer(), invitation.company()),
        format!(
            "{}. It starts at {} and can run for {} minutes.",
            invitation.title(),
            time_and_day(invitation.starts_at()),
            invitation.minutes()
        ),
        format!("What Sapiens observes:\n{}", as_a_list(&WHAT_IS_OBSERVED)),
        format!("What it never reads:\n{}", as_a_list(&WHAT_IS_NEVER_READ)),
        CONNECTIONS_ARE_NOT_OBSERVED_ON_WINDOWS.to_string(),
        CAMERAS_AND_SOUND_INPUTS_ARE_NOT_READ_ON_WINDOWS.to_string(),
        format!(
            "{}'s policy for this interview: {} {}",
            invitation.company(),
            policy_in_words(invitation.policy()),
            how_the_report_travels(invitation)
        ),
    ]
    .join("\n\n")
}
