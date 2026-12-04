// SPDX-License-Identifier: AGPL-3.0-only
#![allow(clippy::unwrap_used, clippy::expect_used, reason = "a test that cannot go on fails there and then")]
use std::time::Duration;

use adapter_replay::{ReplayMachine, Scenario};
use sapiens_application::{JudgeSession, Poller, Ports};
use sapiens_domain::{AiFindingLevel, ConcludeRefusal, EvidenceThisSecond, Usage};

fn poller_for(machine: &ReplayMachine) -> Poller {
    let ports = Ports {
        processes: Box::new(machine.clone()),
        windows: Box::new(machine.clone()),
        input: Box::new(machine.clone()),
        audio: Box::new(machine.clone()),
        cameras: Box::new(machine.clone()),
        focus: Box::new(machine.clone()),
        network: Box::new(machine.clone()),
        environment: Box::new(machine.clone()),
    };
    Poller::new(Box::new(JudgeSession::new()), ports)
}

fn play(scenario: &str, totals_start: u32) -> EvidenceThisSecond {
    let scenario = Scenario::from_json(scenario).unwrap();
    let machine = ReplayMachine::new(&scenario).with_totals_starting_at(totals_start);
    let mut poller = poller_for(&machine);
    poller.begin(scenario.opening.clone(), machine.time_it_has_run()).unwrap();
    let mut report = EvidenceThisSecond::default();
    while machine.advance() {
        report = poller.tick(machine.time_it_has_run());
    }
    report
}

const AGENT: &str = r#"{
  "name": "agent",
  "description": "A terminal in use, an overlay hidden from capture, and the engine the overlay started talking to a model.",
  "origins": {"engine": {"signature": "developer", "launcher": "Overlay"}},
  "steps": [{"repeat": 12, "snapshot": {
      "windows": [{"app": "Overlay", "width": 300, "height": 200, "isNormalLevel": false, "isHiddenFromCapture": true},
                  {"app": "Terminal", "width": 900, "height": 600}],
      "focusedApp": "Terminal", "input": {"keys": 5},
      "connections": {"engine": {"count": 1, "destinations": ["api.anthropic.com"]}}},
    "environment": {"displayCount": 2}}],
  "expect": {}
}"#;

#[test]
fn a_tick_turns_what_the_ports_say_into_evidence() {
    let report = play(AGENT, 0);
    let terminal = report.apps.iter().find(|app| app.name == "Terminal").unwrap();
    assert_eq!(terminal.usage, Usage::ActiveUse);
    assert!(terminal.surfaces.iter().any(|surface| surface.detail.contains("60 keys")), "{:?}", terminal.surfaces);
    assert_eq!(report.not_covered.len(), 1, "the second display is not covered");
    assert_eq!(report.not_covered[0].what, "A second display");
}

#[test]
fn questions_about_origins_are_answered_within_the_same_tick() {
    let report = play(AGENT, 0);
    assert_eq!(report.origins_wanted, Vec::<String>::new());
    let level = |name: &str| {
        report
            .apps
            .iter()
            .find(|app| app.name == name)
            .and_then(|app| app.finding.as_ref())
            .map(|finding| finding.level)
    };
    assert_eq!(level("Overlay"), Some(AiFindingLevel::HiddenAssistant));
    assert_eq!(level("engine"), Some(AiFindingLevel::HiddenAssistant));
    assert_eq!(level("Terminal"), None);
}

#[test]
fn only_input_since_the_session_began_is_counted() {
    let from_zero = play(AGENT, 0);
    let from_a_million = play(AGENT, 1_000_000);
    assert_eq!(from_zero, from_a_million);
}

#[test]
fn a_session_begun_through_the_poller_is_concluded_with_its_report() {
    let scenario = Scenario::from_json(AGENT).unwrap();
    let machine = ReplayMachine::new(&scenario).with_totals_starting_at(1_000_000);
    let mut poller = poller_for(&machine);
    assert_eq!(poller.conclude(scenario.closing.clone()), Err(ConcludeRefusal::NotBegun));

    poller.begin(scenario.opening.clone(), machine.time_it_has_run()).unwrap();
    while machine.advance() {
        poller.tick(machine.time_it_has_run());
    }
    let report = poller.conclude(scenario.closing.clone()).unwrap();
    assert_eq!(report.session.seconds_covered, 12);
    assert_eq!(report.timeline.len(), 1);
    assert_eq!((report.timeline[0].app.as_str(), report.timeline[0].to_second), ("Terminal", 12));
    assert_eq!(report.apps[0].name, "Terminal", "the first second counts only the input made after the session began");
    assert_eq!(report.not_covered[0].what, "A second display");
}

#[test]
fn the_whole_seconds_before_a_first_tick_that_came_late_are_stated_as_not_observed() {
    let scenario = Scenario::from_json(AGENT).unwrap();
    let machine = ReplayMachine::new(&scenario);
    let mut poller = poller_for(&machine);
    poller.begin(scenario.opening.clone(), Duration::from_secs(100)).unwrap();
    machine.advance();
    let first = poller.tick(Duration::from_secs(105));
    assert!(first.not_covered.iter().any(|spot| spot.what == "Time not observed"), "{:?}", first.not_covered);
    let report = poller.conclude(scenario.closing.clone()).unwrap();
    let not_observed = report.not_covered.iter().find(|spot| spot.what == "Time not observed").unwrap();
    assert!(not_observed.detail.contains(" 4s "), "{not_observed:?}");
}
