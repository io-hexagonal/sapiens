// SPDX-License-Identifier: AGPL-3.0-only
use std::fmt;
use std::time::Duration;

use adapter_windows::IdleSleepHeldOff;
use sapiens_application::Poller;
use sapiens_domain::{
    BlindSpot, EndedBy, Invitation, ReportWriter, SessionClosing, SessionOpening, SessionSummary, UtcTimestamp,
};
use sapiens_ffi::documents::session_report_document;

const A_SECOND: Duration = Duration::from_secs(1);

pub trait Clock {
    fn seconds_since_1970(&self) -> u64;

    fn time_it_has_run(&self) -> Duration;

    fn wait(&mut self, how_long: Duration);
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
            SessionRefusal::NotBegun(reason) => write!(formatter, "not begun: {reason}"),
            SessionRefusal::NotConcluded(reason) => write!(formatter, "not concluded: {reason}"),
            SessionRefusal::ReportNotWritten(reason) => write!(formatter, "report not written: {reason}"),
        }
    }
}

impl std::error::Error for SessionRefusal {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    NotAskedFor,
    AfterThisSecond,
    AtOnce,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConcludedSession {
    pub report_as_the_core_wrote_it: Vec<u8>,
    pub session: SessionSummary,
    pub not_covered: Vec<BlindSpot>,
}

pub fn time_left_of_the_second(time_into_the_session: Duration) -> Duration {
    A_SECOND.saturating_sub(Duration::from_nanos(u64::from(time_into_the_session.subsec_nanos())))
}

/// # Errors
/// Says why the session was not concluded, or left no report.
pub fn run(
    poller: &mut Poller,
    invitation: &Invitation,
    written_by: ReportWriter,
    clock: &mut dyn Clock,
    show_when_it_ends: &mut dyn FnMut(&UtcTimestamp),
    ending_the_candidate_asks_for: &mut dyn FnMut() -> Ending,
    show_what_is_not_covered: &mut dyn FnMut(&[BlindSpot]),
) -> Result<ConcludedSession, SessionRefusal> {
    let started_at_seconds = clock.seconds_since_1970();
    let started_at = UtcTimestamp::at_seconds_since_1970(started_at_seconds);
    let had_run_when_it_started = clock.time_it_has_run();
    let opening = SessionOpening::invited(invitation.clone(), started_at);
    let _idle_sleep_held_off_until_it_is_concluded = IdleSleepHeldOff::hold();
    poller
        .begin(opening.clone(), had_run_when_it_started)
        .map_err(|refusal| SessionRefusal::NotBegun(refusal.to_string()))?;
    if let Some(seconds) = opening.seconds_until_its_minutes_run_out() {
        show_when_it_ends(&UtcTimestamp::at_seconds_since_1970(started_at_seconds.saturating_add(seconds)));
    }

    let mut not_covered_as_last_shown: Option<Vec<BlindSpot>> = None;
    let seconds_since_it_started =
        |clock: &dyn Clock| clock.time_it_has_run().saturating_sub(had_run_when_it_started).as_secs();
    let (ended_by, seconds_it_lasted) = loop {
        clock.wait(time_left_of_the_second(clock.time_it_has_run().saturating_sub(had_run_when_it_started)));
        let ending = ending_the_candidate_asks_for();
        if ending == Ending::AtOnce {
            break (EndedBy::Candidate, seconds_since_it_started(clock));
        }
        let evidence = poller.tick(clock.time_it_has_run());
        if not_covered_as_last_shown.as_ref() != Some(&evidence.not_covered) {
            show_what_is_not_covered(&evidence.not_covered);
            not_covered_as_last_shown = Some(evidence.not_covered);
        }
        if ending == Ending::AfterThisSecond {
            break (EndedBy::Candidate, seconds_since_it_started(clock));
        }
        if opening.have_its_minutes_run_out(seconds_since_it_started(clock)) {
            break (EndedBy::Schedule, seconds_since_it_started(clock));
        }
    };

    let closing = SessionClosing {
        ended_at: UtcTimestamp::at_seconds_since_1970(started_at_seconds.saturating_add(seconds_it_lasted)),
        ended_by,
        written_by,
    };
    let report = poller.conclude(closing).map_err(|refusal| SessionRefusal::NotConcluded(refusal.to_string()))?;
    let report_as_the_core_wrote_it =
        session_report_document(&report).map_err(SessionRefusal::ReportNotWritten)?.into_bytes();
    Ok(ConcludedSession { report_as_the_core_wrote_it, session: report.session, not_covered: report.not_covered })
}
