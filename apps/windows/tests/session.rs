// SPDX-License-Identifier: AGPL-3.0-only
#![allow(clippy::unwrap_used, clippy::expect_used, reason = "a test that cannot go on fails there and then")]
mod common;

use std::cell::Cell;
use std::collections::BTreeMap;
use std::time::Duration;

use adapter_windows::{
    IdleSleepHeldOff, WindowsAudioSource, WindowsCameraSource, WindowsEnvironmentSource, WindowsFocusSource,
    WindowsInputSource, WindowsNetworkFeed, WindowsProcessSource, WindowsWindowSource,
};
use common::{invitation_of, ClockWhoseEveryReadingOfTheMachineTakes};
use sapiens_application::{JudgeSession, Poller, Ports};
use sapiens_domain::{
    ConcludeRefusal, EndedBy, Environment, EvidenceThisSecond, Invitation, Origin, ReportWriter, SecondSnapshot,
    SessionClosing, SessionOpening, SessionReport,
};
use sapiens_ports::driven::ProcessSource;
use sapiens_ports::driving::EvidenceSession;
use sapiens_windows::session::{run, time_left_of_the_second, ConcludedSession, Ending, SessionRefusal};
use sapiens_windows::this_build;

const BUILD_OF_THE_TESTS: &str = "2026.12.04-tests";

fn written_by() -> ReportWriter {
    this_build::written_by(Some(BUILD_OF_THE_TESTS)).unwrap()
}

fn report_of(concluded: &ConcludedSession) -> serde_json::Value {
    serde_json::from_slice(&concluded.report_as_the_core_wrote_it).unwrap()
}

fn run_until_its_minutes_run_out(
    invitation: &Invitation,
    clock: &mut ClockWhoseEveryReadingOfTheMachineTakes,
) -> ConcludedSession {
    run(
        &mut sapiens_windows::poller(),
        invitation,
        written_by(),
        clock,
        &mut |_| {},
        &mut || Ending::NotAskedFor,
        &mut |_| {},
    )
    .unwrap()
}

#[cfg(not(windows))]
#[test]
fn a_session_runs_for_the_minutes_of_its_invitation_and_its_report_says_what_was_not_covered() {
    let invitation = invitation_of(5);
    let mut clock = ClockWhoseEveryReadingOfTheMachineTakes::no_time();
    let mut times_shown = 0;
    let mut shown: Vec<sapiens_domain::BlindSpot> = Vec::new();
    let mut ends_at = None;
    let concluded = run(
        &mut sapiens_windows::poller(),
        &invitation,
        written_by(),
        &mut clock,
        &mut |when_it_ends| ends_at = Some(when_it_ends.clone()),
        &mut || Ending::NotAskedFor,
        &mut |not_covered| {
            times_shown += 1;
            shown = not_covered.to_vec();
        },
    )
    .unwrap();

    assert_eq!(concluded.session.ended_by, EndedBy::Schedule);
    assert_eq!(concluded.session.started_at.as_str(), "2026-12-04T10:00:00Z");
    assert_eq!(ends_at.as_ref(), Some(&concluded.session.ended_at), "the end it shows is the end it keeps");
    assert_eq!(clock.has_run, Duration::from_secs(invitation.seconds_a_session_lasts()));
    assert_eq!(times_shown, 1, "what is not covered is shown again only when it changes");
    assert!(shown.iter().any(|spot| spot.what == "Network connections"));

    let report = report_of(&concluded);
    assert_eq!(report["session"]["startedAt"], "2026-12-04T10:00:00Z");
    assert_eq!(report["session"]["endedAt"], "2026-12-04T10:05:00Z");
    assert_eq!(report["session"]["endedBy"], "schedule");
    assert_eq!(report["session"]["isRehearsal"], false);
    assert_eq!(report["session"]["secondsCovered"], 300);
    assert_eq!(report["invitation"], serde_json::to_value(&invitation).unwrap());
    assert!(report["notCovered"].as_array().unwrap().iter().any(|spot| spot["what"] == "Network connections"));
    assert_eq!(report["version"], 3);
    assert_eq!(report["cameraAndMicrophone"]["finding"], serde_json::Value::Null);
}

#[test]
fn the_rules_are_shown_every_second_of_the_session_however_long_reading_the_machine_takes() {
    let invitation = invitation_of(5);
    let mut clock = ClockWhoseEveryReadingOfTheMachineTakes::taking(Duration::from_millis(150));
    let concluded = run_until_its_minutes_run_out(&invitation, &mut clock);

    let report = report_of(&concluded);
    assert_eq!(report["session"]["secondsCovered"], 300, "a second is not a second and the time the reading took");
    assert_eq!(report["session"]["endedAt"], "2026-12-04T10:05:00Z");
    assert_eq!(concluded.session.ended_by, EndedBy::Schedule);
}

#[test]
fn a_reading_that_takes_longer_than_a_second_is_not_made_up_for_and_the_seconds_it_took_are_reported_not_observed() {
    let invitation = invitation_of(5);
    let mut clock = ClockWhoseEveryReadingOfTheMachineTakes::taking(Duration::from_millis(2_300));
    let concluded = run_until_its_minutes_run_out(&invitation, &mut clock);

    let report = report_of(&concluded);
    assert_eq!(report["session"]["secondsCovered"], 100, "one reading every third second, on the second");
    assert_eq!(report["session"]["endedAt"], "2026-12-04T10:05:00Z");
    let time_not_observed: Vec<&serde_json::Value> =
        report["notCovered"].as_array().unwrap().iter().filter(|spot| spot["what"] == "Time not observed").collect();
    assert_eq!(time_not_observed.len(), 1, "{report:#}");
    assert_eq!(
        time_not_observed[0]["detail"],
        "Nothing was observed for 3m 20s of the session, beside the time this report covers.",
        "the two seconds before each of the 100 readings, counted from the moment observing began"
    );
}

#[test]
fn the_wait_before_a_reading_is_what_is_left_of_the_second_the_session_is_in() {
    assert_eq!(time_left_of_the_second(Duration::ZERO), Duration::from_secs(1));
    assert_eq!(time_left_of_the_second(Duration::from_millis(1_150)), Duration::from_millis(850));
    assert_eq!(time_left_of_the_second(Duration::from_millis(7_999)), Duration::from_millis(1));
    assert_eq!(time_left_of_the_second(Duration::from_secs(8)), Duration::from_secs(1));
}

#[test]
fn a_session_ends_in_the_second_its_minutes_run_out_and_not_a_second_before() {
    let invitation = invitation_of(5);
    let mut clock = ClockWhoseEveryReadingOfTheMachineTakes::no_time();
    let seconds_asked_about = Cell::new(0_u64);
    let concluded = run(
        &mut sapiens_windows::poller(),
        &invitation,
        written_by(),
        &mut clock,
        &mut |_| {},
        &mut || {
            seconds_asked_about.set(seconds_asked_about.get() + 1);
            Ending::NotAskedFor
        },
        &mut |_| {},
    )
    .unwrap();
    assert_eq!(seconds_asked_about.get(), 300);
    assert_eq!(concluded.session.ended_by, EndedBy::Schedule);
}

#[test]
fn the_report_says_which_build_wrote_it_and_unknown_when_the_host_was_built_without_one() {
    let invitation = invitation_of(5);
    let concluded = run_until_its_minutes_run_out(&invitation, &mut ClockWhoseEveryReadingOfTheMachineTakes::no_time());
    assert_eq!(
        report_of(&concluded)["writtenBy"],
        serde_json::json!({"version": env!("CARGO_PKG_VERSION"), "build": BUILD_OF_THE_TESTS})
    );
    assert_eq!(
        serde_json::to_value(this_build::written_by(None).unwrap()).unwrap(),
        serde_json::json!({"version": env!("CARGO_PKG_VERSION"), "build": "unknown"})
    );
    assert!(this_build::written_by(Some("windows build 7")).is_err(), "a build is not free text");
}

#[cfg(not(windows))]
#[test]
fn the_report_the_host_seals_is_byte_for_byte_what_the_c_interface_answers_for_the_same_session() {
    const SECONDS_OBSERVED: u64 = 7;
    let invitation = invitation_of(45);
    let mut clock = ClockWhoseEveryReadingOfTheMachineTakes::no_time();
    let seconds_asked_about = Cell::new(0);
    let mut ended_after_the_seconds_observed = || {
        seconds_asked_about.set(seconds_asked_about.get() + 1);
        if seconds_asked_about.get() >= SECONDS_OBSERVED {
            Ending::AfterThisSecond
        } else {
            Ending::NotAskedFor
        }
    };
    let concluded = run(
        &mut sapiens_windows::poller(),
        &invitation,
        written_by(),
        &mut clock,
        &mut |_| {},
        &mut ended_after_the_seconds_observed,
        &mut |_| {},
    )
    .unwrap();

    let mut session = sapiens_application::JudgeSession::new();
    let opening =
        serde_json::json!({"invitation": invitation, "startedAt": "2026-12-04T10:00:00Z", "isRehearsal": false});
    sapiens_ffi::c_interface::begin_json(&mut session, &opening.to_string());
    let environment =
        serde_json::to_value(sapiens_ports::driven::EnvironmentSource::facts(&mut WindowsEnvironmentSource::new()))
            .unwrap();
    let a_second_with_nothing_in_view =
        serde_json::json!({"snapshot": {"isNetworkVisible": false}, "environment": environment});
    for _ in 0..SECONDS_OBSERVED {
        sapiens_ffi::c_interface::observe_json(&mut session, &a_second_with_nothing_in_view.to_string());
    }
    let closing = serde_json::json!({
        "endedAt": "2026-12-04T10:00:07Z",
        "endedBy": "candidate",
        "writtenBy": {"version": env!("CARGO_PKG_VERSION"), "build": BUILD_OF_THE_TESTS},
    });
    let answered = sapiens_ffi::c_interface::conclude_json(&mut session, &closing.to_string());

    assert!(answered.contains(r#""secondsCovered":7"#), "{answered}");
    assert_eq!(String::from_utf8(concluded.report_as_the_core_wrote_it).unwrap(), answered);
}

#[test]
fn a_session_the_candidate_ends_says_so_and_ends_in_the_second_it_was_ended() {
    let invitation = invitation_of(45);
    let mut clock = ClockWhoseEveryReadingOfTheMachineTakes::no_time();
    let seconds_asked_about = Cell::new(0);
    let mut ended_after_twenty_seconds = || {
        seconds_asked_about.set(seconds_asked_about.get() + 1);
        if seconds_asked_about.get() >= 20 {
            Ending::AfterThisSecond
        } else {
            Ending::NotAskedFor
        }
    };
    let concluded = run(
        &mut sapiens_windows::poller(),
        &invitation,
        written_by(),
        &mut clock,
        &mut |_| {},
        &mut ended_after_twenty_seconds,
        &mut |_| {},
    )
    .unwrap();

    assert_eq!(concluded.session.ended_by, EndedBy::Candidate);
    assert_eq!(report_of(&concluded)["session"]["endedBy"], "candidate");
    assert_eq!(report_of(&concluded)["session"]["endedAt"], "2026-12-04T10:00:20Z");
    assert_eq!(concluded.session.seconds_covered, 20);
}

#[test]
fn a_session_asked_to_end_at_once_ends_before_the_machine_is_read_again() {
    let looks = Cell::new(0);
    let concluded = run(
        &mut sapiens_windows::poller(),
        &invitation_of(45),
        written_by(),
        &mut ClockWhoseEveryReadingOfTheMachineTakes::no_time(),
        &mut |_| {},
        &mut || {
            looks.set(looks.get() + 1);
            if looks.get() >= 5 {
                Ending::AtOnce
            } else {
                Ending::NotAskedFor
            }
        },
        &mut |_| {},
    )
    .unwrap();

    assert_eq!(concluded.session.ended_by, EndedBy::Candidate);
    assert_eq!(report_of(&concluded)["session"]["endedAt"], "2026-12-04T10:00:05Z");
    assert_eq!(concluded.session.seconds_covered, 4);
}

#[test]
fn idle_sleep_is_held_off_from_the_start_of_the_session_until_it_is_concluded() {
    let mut held_when_it_began = false;
    let mut held_every_second = true;
    assert!(!IdleSleepHeldOff::is_held_on_this_thread());
    run(
        &mut sapiens_windows::poller(),
        &invitation_of(5),
        written_by(),
        &mut ClockWhoseEveryReadingOfTheMachineTakes::no_time(),
        &mut |_| held_when_it_began = IdleSleepHeldOff::is_held_on_this_thread(),
        &mut || {
            held_every_second &= IdleSleepHeldOff::is_held_on_this_thread();
            Ending::NotAskedFor
        },
        &mut |_| {},
    )
    .unwrap();

    assert!(held_when_it_began && held_every_second);
    assert!(!IdleSleepHeldOff::is_held_on_this_thread(), "it is let go once the session is concluded");
}

struct RulesThatFailOnce {
    rules: JudgeSession,
    seconds_shown: u32,
    second_that_fails: Option<u32>,
}

impl EvidenceSession for RulesThatFailOnce {
    fn begin(&mut self, opening: SessionOpening) {
        self.rules.begin(opening);
    }

    fn restart_rules(&mut self) {
        self.second_that_fails = None;
        self.rules.restart_rules();
    }

    fn observe(&mut self, snapshot: &SecondSnapshot, environment: &Environment) -> EvidenceThisSecond {
        self.seconds_shown += 1;
        assert_ne!(Some(self.seconds_shown), self.second_that_fails, "told to fail on this second");
        self.rules.observe(snapshot, environment)
    }

    fn learn(&mut self, origins: Vec<(String, Origin)>) -> EvidenceThisSecond {
        self.rules.learn(origins)
    }

    fn conclude(&mut self, closing: SessionClosing) -> Result<SessionReport, ConcludeRefusal> {
        self.rules.conclude(closing)
    }
}

fn ports_reading_processes_with(processes: Box<dyn ProcessSource>) -> Ports {
    Ports {
        processes,
        windows: Box::new(WindowsWindowSource::new()),
        input: Box::new(WindowsInputSource::new()),
        audio: Box::new(WindowsAudioSource::new()),
        cameras: Box::new(WindowsCameraSource::new()),
        focus: Box::new(WindowsFocusSource::new()),
        network: Box::new(WindowsNetworkFeed::new()),
        environment: Box::new(WindowsEnvironmentSource::new()),
    }
}

struct ProcessesThatFailToBeReadOnce {
    readings: u32,
    reading_that_fails: u32,
}

impl ProcessSource for ProcessesThatFailToBeReadOnce {
    fn reset(&mut self) {}

    fn cpu_by_app(&mut self) -> BTreeMap<String, f64> {
        self.readings += 1;
        assert_ne!(self.readings, self.reading_that_fails, "told to fail on this reading");
        BTreeMap::new()
    }

    fn origin_of(&mut self, _app: &str) -> Origin {
        Origin::default()
    }
}

#[test]
fn a_reading_of_the_machine_that_fails_loses_its_second_and_the_session_goes_on_to_its_end() {
    let processes = ProcessesThatFailToBeReadOnce { readings: 0, reading_that_fails: 120 };
    let mut poller = Poller::new(Box::new(JudgeSession::new()), ports_reading_processes_with(Box::new(processes)));
    let concluded = run(
        &mut poller,
        &invitation_of(5),
        written_by(),
        &mut ClockWhoseEveryReadingOfTheMachineTakes::no_time(),
        &mut |_| {},
        &mut || Ending::NotAskedFor,
        &mut |_| {},
    )
    .unwrap();

    let report = report_of(&concluded);
    assert_eq!(report["session"]["endedAt"], "2026-12-04T10:05:00Z");
    assert_eq!(report["session"]["secondsCovered"], 299);
    assert!(
        report["notCovered"].as_array().unwrap().iter().any(|spot| spot["what"] == "Time not observed"),
        "{report:#}"
    );
}

struct RulesThatCannotConclude {
    rules: JudgeSession,
}

impl EvidenceSession for RulesThatCannotConclude {
    fn begin(&mut self, opening: SessionOpening) {
        self.rules.begin(opening);
    }

    fn restart_rules(&mut self) {
        self.rules.restart_rules();
    }

    fn observe(&mut self, snapshot: &SecondSnapshot, environment: &Environment) -> EvidenceThisSecond {
        self.rules.observe(snapshot, environment)
    }

    fn learn(&mut self, origins: Vec<(String, Origin)>) -> EvidenceThisSecond {
        self.rules.learn(origins)
    }

    fn conclude(&mut self, _closing: SessionClosing) -> Result<SessionReport, ConcludeRefusal> {
        panic!("told to fail on every conclusion")
    }
}

#[test]
fn rules_that_fail_again_when_the_session_is_concluded_end_it_without_a_report_and_without_ending_the_host() {
    let rules = RulesThatCannotConclude { rules: JudgeSession::new() };
    let mut poller = Poller::new(Box::new(rules), sapiens_windows_ports());
    let refusal = run(
        &mut poller,
        &invitation_of(5),
        written_by(),
        &mut ClockWhoseEveryReadingOfTheMachineTakes::no_time(),
        &mut |_| {},
        &mut || Ending::AfterThisSecond,
        &mut |_| {},
    )
    .unwrap_err();
    assert!(matches!(refusal, SessionRefusal::NotConcluded(_)), "{refusal:?}");
}

fn sapiens_windows_ports() -> Ports {
    ports_reading_processes_with(Box::new(WindowsProcessSource::new()))
}

#[test]
fn a_session_whose_rules_fail_goes_on_to_its_end_and_its_report_says_the_rules_restarted() {
    let ports = sapiens_windows_ports();
    let rules = RulesThatFailOnce { rules: JudgeSession::new(), seconds_shown: 0, second_that_fails: Some(120) };
    let mut poller = Poller::new(Box::new(rules), ports);
    let invitation = invitation_of(5);
    let mut said_the_rules_restarted = false;
    let concluded = run(
        &mut poller,
        &invitation,
        written_by(),
        &mut ClockWhoseEveryReadingOfTheMachineTakes::no_time(),
        &mut |_| {},
        &mut || Ending::NotAskedFor,
        &mut |not_covered| said_the_rules_restarted |= not_covered.iter().any(|spot| spot.what == "The evidence rules"),
    )
    .unwrap();

    assert!(said_the_rules_restarted, "the candidate is told while the session runs");
    let report = report_of(&concluded);
    assert_eq!(report["session"]["endedBy"], "schedule");
    assert_eq!(report["session"]["endedAt"], "2026-12-04T10:05:00Z");
    assert!(report["notCovered"].as_array().unwrap().iter().any(|spot| spot["what"] == "The evidence rules"));
}
