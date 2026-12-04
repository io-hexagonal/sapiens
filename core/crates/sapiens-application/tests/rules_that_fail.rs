// SPDX-License-Identifier: AGPL-3.0-only
#![allow(clippy::unwrap_used, clippy::expect_used, reason = "a test that cannot go on fails there and then")]
use std::cell::Cell;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::time::Duration;

use adapter_replay::{ReplayMachine, Scenario};
use sapiens_application::{session_for_a_host, JudgeSession, Poller, Ports};
use sapiens_domain::{
    ConcludeRefusal, Environment, EvidenceThisSecond, Origin, RulesFailedAgain, SecondSnapshot, SessionClosing,
    SessionOpening, SessionReport,
};
use sapiens_ports::driven::{Focus, FocusSource, ProcessSource};
use sapiens_ports::driving::EvidenceSession;

const A_QUIET_MINUTE: &str = r#"{
  "name": "a-quiet-minute",
  "description": "An editor in use for a minute.",
  "steps": [{"repeat": 60, "snapshot": {
      "windows": [{"app": "Editor", "width": 900, "height": 600}],
      "focusedApp": "Editor", "input": {"keys": 5}}}],
  "expect": {}
}"#;

#[derive(Default)]
struct RulesThatFail {
    rules: JudgeSession,
    seconds_shown: u32,
    second_that_fails: Option<u32>,
    fails_to_begin: bool,
    fails_to_learn: bool,
    fails_to_conclude: bool,
    fails_again_after_a_restart: bool,
    restarts: u32,
}

impl EvidenceSession for RulesThatFail {
    fn begin(&mut self, opening: SessionOpening) {
        assert!(!self.fails_to_begin, "told to fail when it begins");
        self.rules.begin(opening);
    }

    fn restart_rules(&mut self) {
        self.restarts += 1;
        if !(self.fails_again_after_a_restart && self.restarts == 1) {
            self.second_that_fails = None;
            self.fails_to_begin = false;
            self.fails_to_learn = false;
            self.fails_to_conclude = false;
        }
        self.rules.restart_rules();
    }

    fn observe(&mut self, snapshot: &SecondSnapshot, environment: &Environment) -> EvidenceThisSecond {
        self.seconds_shown += 1;
        assert_ne!(Some(self.seconds_shown), self.second_that_fails, "told to fail on this second");
        self.rules.observe(snapshot, environment)
    }

    fn learn(&mut self, origins: Vec<(String, Origin)>) -> EvidenceThisSecond {
        assert!(!self.fails_to_learn, "told to fail when it learns");
        self.rules.learn(origins)
    }

    fn conclude(&mut self, closing: SessionClosing) -> Result<SessionReport, ConcludeRefusal> {
        assert!(!self.fails_to_conclude, "told to fail when it concludes");
        self.rules.conclude(closing)
    }
}

fn ports_of(machine: &ReplayMachine) -> Ports {
    Ports {
        processes: Box::new(machine.clone()),
        windows: Box::new(machine.clone()),
        input: Box::new(machine.clone()),
        audio: Box::new(machine.clone()),
        cameras: Box::new(machine.clone()),
        focus: Box::new(machine.clone()),
        network: Box::new(machine.clone()),
        environment: Box::new(machine.clone()),
    }
}

fn poller_over(machine: &ReplayMachine, session: RulesThatFail) -> Poller {
    Poller::new(Box::new(session), ports_of(machine))
}

struct FocusThatFailsOnASecond {
    machine: ReplayMachine,
    seconds_read: u32,
    second_that_fails: u32,
}

impl FocusSource for FocusThatFailsOnASecond {
    fn focus(&mut self) -> Focus {
        self.seconds_read += 1;
        assert_ne!(self.seconds_read, self.second_that_fails, "told to fail on this second");
        self.machine.focus()
    }
}

fn what_the_rules_say_of_themselves(evidence: &EvidenceThisSecond) -> Vec<&str> {
    evidence
        .not_covered
        .iter()
        .filter(|spot| spot.what == "The evidence rules")
        .map(|spot| spot.detail.as_str())
        .collect()
}

#[test]
fn a_tick_in_which_the_rules_fail_restarts_them_and_says_so_and_the_session_is_still_concluded() {
    let scenario = Scenario::from_json(A_QUIET_MINUTE).unwrap();
    let machine = ReplayMachine::new(&scenario);
    let mut poller = poller_over(&machine, RulesThatFail { second_that_fails: Some(21), ..RulesThatFail::default() });
    poller.begin(scenario.opening.clone(), machine.time_it_has_run()).unwrap();

    let mut evidence_of_each_second = Vec::new();
    while machine.advance() {
        evidence_of_each_second.push(poller.tick(machine.time_it_has_run()));
    }
    assert_eq!(evidence_of_each_second.len(), 60, "no tick unwound into the host");
    assert_eq!(what_the_rules_say_of_themselves(&evidence_of_each_second[19]), Vec::<&str>::new());
    assert_eq!(
        what_the_rules_say_of_themselves(&evidence_of_each_second[20]),
        ["Restarted after an error, 20s into the session. What was seen before then will not be in the report."]
    );
    assert_eq!(evidence_of_each_second[20].apps, [], "what the rules saw before they failed is gone");
    assert_eq!(evidence_of_each_second[59].apps[0].name, "Editor", "and they go on seeing after it");

    let report = poller.conclude(scenario.closing.clone()).unwrap();
    assert_eq!(report.session.seconds_covered, 39, "the seconds after the restart, without the one that failed");
    assert!(report.not_covered.iter().any(|spot| spot.detail.starts_with("Restarted after an error, 20s into")));
}

#[test]
fn rules_that_fail_while_they_learn_are_restarted_too() {
    let scenario = Scenario::from_json(A_QUIET_MINUTE).unwrap();
    let machine = ReplayMachine::new(&scenario);
    let mut poller = poller_over(&machine, RulesThatFail { fails_to_learn: true, ..RulesThatFail::default() });
    poller.begin(scenario.opening.clone(), machine.time_it_has_run()).unwrap();
    machine.advance();
    let evidence = poller.tick(machine.time_it_has_run());
    assert_eq!(
        what_the_rules_say_of_themselves(&evidence),
        ["Restarted after an error, 1s into the session. What was seen before then will not be in the report."]
    );
    machine.advance();
    let evidence = poller.tick(machine.time_it_has_run());
    assert_eq!(what_the_rules_say_of_themselves(&evidence).len(), 1, "one restart, not one a call");
}

#[test]
fn rules_that_fail_at_the_end_are_restarted_and_the_session_still_leaves_a_report_that_says_so() {
    let scenario = Scenario::from_json(A_QUIET_MINUTE).unwrap();
    let machine = ReplayMachine::new(&scenario);
    let mut poller = poller_over(&machine, RulesThatFail { fails_to_conclude: true, ..RulesThatFail::default() });
    poller.begin(scenario.opening.clone(), machine.time_it_has_run()).unwrap();
    while machine.advance() {
        poller.tick(machine.time_it_has_run());
    }
    let report = poller.conclude(scenario.closing.clone()).unwrap();
    assert_eq!(report.session.seconds_covered, 0);
    assert!(report.not_covered.iter().any(|spot| spot.detail
        == "Restarted after an error, 1m 00s into the session. What was seen before then is not in this report."));
}

#[test]
fn a_session_that_was_not_begun_is_still_refused_and_no_rules_are_restarted_for_it() {
    let mut session = session_for_a_host();
    let scenario = Scenario::from_json(A_QUIET_MINUTE).unwrap();
    assert_eq!(session.conclude(scenario.closing), Err(ConcludeRefusal::NotBegun));
}

#[test]
fn a_reading_of_the_machine_that_fails_leaves_the_second_unshown_and_says_so_in_the_second_after() {
    let scenario = Scenario::from_json(A_QUIET_MINUTE).unwrap();
    let machine = ReplayMachine::new(&scenario);
    let focus = FocusThatFailsOnASecond { machine: machine.clone(), seconds_read: 0, second_that_fails: 11 };
    let ports = Ports { focus: Box::new(focus), ..ports_of(&machine) };
    let mut poller = Poller::new(Box::new(JudgeSession::new()), ports);
    poller.begin(scenario.opening.clone(), machine.time_it_has_run()).unwrap();

    let mut evidence_of_each_second = Vec::new();
    while machine.advance() {
        evidence_of_each_second.push(poller.tick(machine.time_it_has_run()));
    }
    assert_eq!(evidence_of_each_second.len(), 60, "no tick unwound into the host");
    assert_eq!(evidence_of_each_second[10], evidence_of_each_second[9], "the second not shown says what the last did");
    let stated: Vec<&str> = evidence_of_each_second[11].not_covered.iter().map(|spot| spot.what.as_str()).collect();
    assert_eq!(stated, ["Time not observed"]);

    let report = poller.conclude(scenario.closing.clone()).unwrap();
    assert_eq!(report.session.seconds_covered, 59);
    assert!(report.not_covered.iter().any(|spot| spot.what == "Time not observed"));
}

#[test]
fn rules_that_fail_again_as_soon_as_they_are_restarted_do_not_unwind_into_the_host_and_are_restarted_once_more() {
    let scenario = Scenario::from_json(A_QUIET_MINUTE).unwrap();
    let machine = ReplayMachine::new(&scenario);
    let failing = RulesThatFail { fails_to_learn: true, fails_again_after_a_restart: true, ..RulesThatFail::default() };
    let mut poller = poller_over(&machine, failing);
    poller.begin(scenario.opening.clone(), machine.time_it_has_run()).unwrap();
    let mut seconds = 0;
    while machine.advance() {
        poller.tick(machine.time_it_has_run());
        seconds += 1;
    }
    assert_eq!(seconds, 60, "no tick unwound into the host");
    let report = poller.conclude(scenario.closing.clone()).unwrap();
    assert!(report.not_covered.iter().any(|spot| spot.what == "The evidence rules"));
    assert!(
        !report.not_covered.iter().any(|spot| spot.what == "Time not observed"),
        "a second whose learning failed was still observed, so no time goes unobserved: {:?}",
        report.not_covered
    );
}

#[test]
fn rules_that_fail_at_the_end_again_once_restarted_leave_a_refusal_and_do_not_unwind_into_the_host() {
    let scenario = Scenario::from_json(A_QUIET_MINUTE).unwrap();
    let machine = ReplayMachine::new(&scenario);
    let failing =
        RulesThatFail { fails_to_conclude: true, fails_again_after_a_restart: true, ..RulesThatFail::default() };
    let mut poller = poller_over(&machine, failing);
    poller.begin(scenario.opening.clone(), machine.time_it_has_run()).unwrap();
    machine.advance();
    poller.tick(Duration::ZERO);
    assert_eq!(poller.conclude(scenario.closing.clone()), Err(ConcludeRefusal::RulesFailedAgain));
}

#[test]
fn rules_that_fail_to_begin_once_are_restarted_and_begin_the_session() {
    let scenario = Scenario::from_json(A_QUIET_MINUTE).unwrap();
    let machine = ReplayMachine::new(&scenario);
    let mut poller = poller_over(&machine, RulesThatFail { fails_to_begin: true, ..RulesThatFail::default() });
    assert_eq!(poller.begin(scenario.opening.clone(), machine.time_it_has_run()), Ok(()));
    while machine.advance() {
        poller.tick(machine.time_it_has_run());
    }
    assert_eq!(poller.conclude(scenario.closing.clone()).unwrap().session.seconds_covered, 60);
}

#[test]
fn rules_that_fail_to_begin_again_once_restarted_refuse_the_session_so_the_host_starts_none() {
    let scenario = Scenario::from_json(A_QUIET_MINUTE).unwrap();
    let machine = ReplayMachine::new(&scenario);
    let failing = RulesThatFail { fails_to_begin: true, fails_again_after_a_restart: true, ..RulesThatFail::default() };
    let mut poller = poller_over(&machine, failing);
    assert_eq!(poller.begin(scenario.opening.clone(), machine.time_it_has_run()), Err(RulesFailedAgain));
    assert_eq!(poller.conclude(scenario.closing.clone()), Err(ConcludeRefusal::NotBegun));
    assert_eq!(poller.begin(scenario.opening.clone(), machine.time_it_has_run()), Ok(()), "the next one begins");
}

const ONE_SECOND_OF_AN_APP_WHOSE_ORIGIN_IS_WANTED: &str = r#"{
  "name": "an-origin-wanted-in-the-last-second",
  "description": "A tool seen for the first time in the last second, so its origin is wanted when the session ends.",
  "origins": {"tool": {"signature": "developer", "location": "/Applications/Tool.app"}},
  "steps": [{"snapshot": {"windows": [{"app": "tool", "width": 900, "height": 600}],
      "focusedApp": "tool", "input": {"keys": 5}}}],
  "expect": {}
}"#;

struct ProcessesWhoseOriginFailsToBeRead {
    machine: ReplayMachine,
    readings_that_fail: u32,
    readings: Rc<Cell<u32>>,
}

impl ProcessSource for ProcessesWhoseOriginFailsToBeRead {
    fn reset(&mut self) {}

    fn cpu_by_app(&mut self) -> BTreeMap<String, f64> {
        self.machine.cpu_by_app()
    }

    fn origin_of(&mut self, app: &str) -> Origin {
        self.readings.set(self.readings.get() + 1);
        assert!(self.readings.get() > self.readings_that_fail, "told to fail on this reading");
        self.machine.origin_of(app)
    }
}

fn concluded_when_the_origin_fails_to_be_read(
    readings_that_fail: u32,
) -> (Result<SessionReport, ConcludeRefusal>, u32) {
    let scenario = Scenario::from_json(ONE_SECOND_OF_AN_APP_WHOSE_ORIGIN_IS_WANTED).unwrap();
    let machine = ReplayMachine::new(&scenario);
    let readings = Rc::new(Cell::new(0));
    let processes = ProcessesWhoseOriginFailsToBeRead {
        machine: machine.clone(),
        readings_that_fail,
        readings: Rc::clone(&readings),
    };
    let ports = Ports { processes: Box::new(processes), ..ports_of(&machine) };
    let mut poller = Poller::new(Box::new(JudgeSession::new()), ports);
    poller.begin(scenario.opening.clone(), machine.time_it_has_run()).unwrap();
    while machine.advance() {
        assert_eq!(poller.tick(machine.time_it_has_run()).origins_wanted, ["tool"], "the tick could not answer it");
    }
    (poller.conclude(scenario.closing.clone()), readings.get())
}

#[test]
fn an_origin_that_failed_to_be_read_in_the_last_second_is_read_again_when_the_session_is_concluded() {
    let (concluded, readings) = concluded_when_the_origin_fails_to_be_read(1);
    assert_eq!(concluded.unwrap().session.seconds_covered, 1);
    assert_eq!(readings, 2, "read in the last second, then once when the session is concluded");
}

#[test]
fn an_origin_that_cannot_be_read_again_is_concluded_as_unknown_instead_of_leaving_no_report() {
    let (concluded, readings) = concluded_when_the_origin_fails_to_be_read(u32::MAX);
    assert_eq!(concluded.unwrap().session.seconds_covered, 1);
    assert_eq!(readings, 3, "read in the last second, then twice when the session is concluded");
}
