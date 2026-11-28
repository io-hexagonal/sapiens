// SPDX-License-Identifier: AGPL-3.0-only

//! The poller, fed by a machine that plays a scenario back through the driven ports.

use adapter_replay::{ReplayMachine, Scenario};
use sapiens_application::{JudgeSession, Poller, Ports};
use sapiens_domain::{Assessment, Level, Report};

fn poller_for(machine: &ReplayMachine) -> Poller {
    let ports = Ports {
        processes: Box::new(machine.clone()),
        windows: Box::new(machine.clone()),
        input: Box::new(machine.clone()),
        audio: Box::new(machine.clone()),
        focus: Box::new(machine.clone()),
        network: Box::new(machine.clone()),
        environment: Box::new(machine.clone()),
    };
    Poller::new(Box::new(JudgeSession::new()), ports)
}

fn play(scenario: &str, counters_start: u32) -> Report {
    let machine = ReplayMachine::new(Scenario::from_json(scenario).unwrap()).with_counters_starting_at(counters_start);
    let mut poller = poller_for(&machine);
    poller.start();
    let mut report = Report::default();
    while machine.advance() {
        report = poller.tick();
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
      "connections": {"engine": {"count": 1, "hosts": ["api.anthropic.com"]}},
      "bundledApps": ["Terminal"]},
    "context": {"displayCount": 2}}],
  "expect": {}
}"#;

#[test]
fn a_tick_turns_what_the_ports_say_into_verdicts() {
    let report = play(AGENT, 0);
    let terminal = report.apps.iter().find(|app| app.name == "Terminal").unwrap();
    assert_eq!(terminal.assessment, Assessment::ActiveUse);
    assert!(terminal.is_bundled_app);
    assert!(terminal.leaves.iter().any(|leaf| leaf.detail.contains("60 keys")), "{:?}", terminal.leaves);
    assert_eq!(report.notes.len(), 1, "the second display is noted");
}

#[test]
fn questions_about_origins_are_answered_within_the_same_tick() {
    let report = play(AGENT, 0);
    assert_eq!(report.wants_origin, Vec::<String>::new());
    let level =
        |name: &str| report.apps.iter().find(|app| app.name == name).and_then(|app| app.ai.as_ref()).map(|ai| ai.level);
    assert_eq!(level("Overlay"), Some(Level::HiddenAssistant));
    assert_eq!(level("engine"), Some(Level::HiddenAssistant));
    assert_eq!(level("Terminal"), None);
}

#[test]
fn only_input_since_the_session_began_is_counted() {
    let from_zero = play(AGENT, 0);
    let from_a_million = play(AGENT, 1_000_000);
    assert_eq!(from_zero, from_a_million);
}
