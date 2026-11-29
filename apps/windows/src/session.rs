// SPDX-License-Identifier: AGPL-3.0-only
use std::fmt;

use sapiens_application::Poller;
use sapiens_domain::{BlindSpot, EndedBy, Invitation, ReportWriter, SessionClosing, SessionOpening, UtcTimestamp};
use sapiens_ffi::session_report_document;

use crate::utc::timestamp;

const SECONDS_IN_A_MINUTE: u64 = 60;
const BUILD_THAT_WRITES_THE_REPORT: &str = "windows";

pub trait Clock {
    fn seconds_since_1970(&self) -> u64;

    fn wait_a_second(&mut self);
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionRefusal {
    NotBegun(String),
    NotConcluded(String),
    ReportNotWritten(String),
}

impl fmt::Display for SessionRefusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SessionRefusal::NotBegun(reason) => write!(formatter, "The session could not start. {reason}"),
            SessionRefusal::NotConcluded(reason) => write!(formatter, "The session ended without a report. {reason}"),
            SessionRefusal::ReportNotWritten(reason) => write!(formatter, "The report could not be written. {reason}"),
        }
    }
}

impl std::error::Error for SessionRefusal {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConcludedSession {
    pub report_as_the_core_wrote_it: Vec<u8>,
    pub started_at: String,
    pub ended_by: EndedBy,
}

pub fn ends_at(invitation: &Invitation, started_at_seconds: u64) -> u64 {
    started_at_seconds + u64::from(invitation.minutes()) * SECONDS_IN_A_MINUTE
}

/// # Errors
/// Says why the session did not begin, was not concluded, or left no report.
pub fn run(
    poller: &mut Poller,
    invitation: &Invitation,
    clock: &mut dyn Clock,
    has_the_candidate_ended_it: &dyn Fn() -> bool,
    show_what_is_not_covered: &mut dyn FnMut(&[BlindSpot]),
) -> Result<ConcludedSession, SessionRefusal> {
    let started_at_seconds = clock.seconds_since_1970();
    let started_at = timestamp(started_at_seconds);
    poller.begin(SessionOpening::invited(invitation.clone(), in_utc(&started_at).map_err(SessionRefusal::NotBegun)?));

    let mut not_covered_as_last_shown: Option<Vec<BlindSpot>> = None;
    let ended_by = loop {
        clock.wait_a_second();
        let evidence = poller.tick();
        if not_covered_as_last_shown.as_ref() != Some(&evidence.not_covered) {
            show_what_is_not_covered(&evidence.not_covered);
            not_covered_as_last_shown = Some(evidence.not_covered);
        }
        if has_the_candidate_ended_it() {
            break EndedBy::Candidate;
        }
        if clock.seconds_since_1970() >= ends_at(invitation, started_at_seconds) {
            break EndedBy::Schedule;
        }
    };

    let closing = SessionClosing {
        ended_at: in_utc(&timestamp(clock.seconds_since_1970())).map_err(SessionRefusal::NotConcluded)?,
        ended_by,
        written_by: ReportWriter::stating(env!("CARGO_PKG_VERSION"), BUILD_THAT_WRITES_THE_REPORT)
            .map_err(|refusal| SessionRefusal::NotConcluded(refusal.to_string()))?,
    };
    let report = poller.conclude(closing).map_err(|refusal| SessionRefusal::NotConcluded(refusal.to_string()))?;
    let report_as_the_core_wrote_it =
        session_report_document(&report).map_err(SessionRefusal::ReportNotWritten)?.into_bytes();
    Ok(ConcludedSession { report_as_the_core_wrote_it, started_at, ended_by })
}

fn in_utc(timestamp: &str) -> Result<UtcTimestamp, String> {
    UtcTimestamp::try_from(timestamp).map_err(|refusal| refusal.to_string())
}
