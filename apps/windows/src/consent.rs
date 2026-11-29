// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_domain::{Invitation, ObservationLevel, Policy};

const OBSERVED_AT_EVERY_LEVEL: [&str; 5] = [
    "Which apps are running and in use",
    "Windows that hide from screen sharing",
    "Which apps use the microphone",
    "Which camera and microphone devices are in use, and who provides them",
    "How much you type and click, as counts",
];
const OBSERVED_ONLY_AT_THE_FULL_LEVEL: &str = "Which services apps contact, once you approve it with your password";

pub const WHAT_IS_NEVER_READ: [&str; 5] = [
    "Your screen, or anything in a window",
    "What you type or say",
    "Your camera's picture or your microphone's sound",
    "Window titles or web addresses",
    "Anything outside the session",
];

pub const CONNECTIONS_ARE_NOT_OBSERVED_ON_WINDOWS: &str =
    "On Windows, Sapiens does not observe connections yet, at any level. The report says so.";

pub const CAMERA_AND_MICROPHONE_DEVICES_ARE_NOT_READ_ON_WINDOWS: &str =
    "On Windows, Sapiens does not read camera and microphone devices yet. The report says so.";

pub fn what_is_observed(level: ObservationLevel) -> Vec<&'static str> {
    match level {
        ObservationLevel::Standard => OBSERVED_AT_EVERY_LEVEL.to_vec(),
        ObservationLevel::Full => [&OBSERVED_AT_EVERY_LEVEL[..], &[OBSERVED_ONLY_AT_THE_FULL_LEVEL]].concat(),
    }
}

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

pub fn what_the_candidate_agrees_to(invitation: &Invitation) -> String {
    let as_a_list = |items: &[&str]| items.iter().map(|item| format!("  - {item}")).collect::<Vec<String>>().join("\n");
    [
        format!("{} at {} is asking you to run Sapiens.", invitation.interviewer(), invitation.company()),
        format!(
            "{}. It starts at {} and can run for {} minutes.",
            invitation.title(),
            invitation.starts_at().as_str(),
            invitation.minutes()
        ),
        format!("What Sapiens observes:\n{}", as_a_list(&what_is_observed(invitation.level()))),
        format!("What it never reads:\n{}", as_a_list(&WHAT_IS_NEVER_READ)),
        CONNECTIONS_ARE_NOT_OBSERVED_ON_WINDOWS.to_string(),
        CAMERA_AND_MICROPHONE_DEVICES_ARE_NOT_READ_ON_WINDOWS.to_string(),
        format!(
            "{}'s policy for this interview: {} {}",
            invitation.company(),
            policy_in_words(invitation.policy()),
            how_the_report_travels(invitation)
        ),
    ]
    .join("\n\n")
}
