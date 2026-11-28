// SPDX-License-Identifier: AGPL-3.0-only

//! End to end: every scenario in `fixtures/scenarios` is run twice, once through the C
//! interface a foreign host uses and once through the driven ports a Rust host uses, and
//! the two must agree with the scenario and with each other. The macOS app's tests run the
//! same files through its own bridge.

use std::ffi::CStr;
use std::path::PathBuf;

use adapter_replay::{ReplayMachine, Scenario};
use sapiens_application::{JudgeSession, Poller, Ports};
use sapiens_core::{
    sapiens_core_version, sapiens_session_free, sapiens_session_learn, sapiens_session_new, sapiens_session_observe,
    sapiens_session_reset, sapiens_string_free,
};
use sapiens_domain::Report;

fn scenarios() -> Vec<Scenario> {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/scenarios");
    let mut paths: Vec<PathBuf> = std::fs::read_dir(&folder)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", folder.display()))
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "json"))
        .collect();
    paths.sort();
    assert!(paths.len() >= 10, "the scenarios are missing");
    paths
        .iter()
        .map(|path| {
            let scenario = Scenario::from_json(&std::fs::read_to_string(path).unwrap())
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            assert_eq!(
                Some(scenario.name.as_str()),
                path.file_stem().and_then(|stem| stem.to_str()),
                "name matches file"
            );
            scenario
        })
        .collect()
}

/// Sends one request through the C interface and returns the report, or panics with the error.
///
/// # Safety
/// `session` must be a live session.
unsafe fn ask(
    call: unsafe extern "C" fn(*mut sapiens_ffi::SessionHandle, *const u8, usize) -> *mut std::ffi::c_char,
    session: *mut sapiens_ffi::SessionHandle,
    request: &serde_json::Value,
) -> Report {
    let bytes = serde_json::to_vec(request).unwrap();
    // SAFETY: the session is live, the slice is valid, and the reply is freed exactly once below.
    let pointer = unsafe { call(session, bytes.as_ptr(), bytes.len()) };
    let text = unsafe { CStr::from_ptr(pointer) }.to_str().unwrap().to_owned();
    unsafe { sapiens_string_free(pointer) };
    let mut reply: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert!(reply.get("error").is_none(), "the core answered with an error: {text}");
    serde_json::from_value(reply["report"].take()).unwrap()
}

/// What a host that is not written in Rust does: JSON in, JSON out, one call per second.
fn through_the_c_interface(scenario: &Scenario) -> Report {
    let session = sapiens_session_new();
    let mut report = Report::default();
    for frame in scenario.frames() {
        let request = serde_json::json!({"snapshot": frame.snapshot, "context": frame.context});
        // SAFETY: `session` is live until the free below.
        report = unsafe { ask(sapiens_session_observe, session, &request) };
        if !report.wants_origin.is_empty() {
            let origins: serde_json::Map<String, serde_json::Value> = report
                .wants_origin
                .iter()
                .map(|app| (app.clone(), serde_json::to_value(scenario.origin_of(app)).unwrap()))
                .collect();
            report = unsafe { ask(sapiens_session_learn, session, &serde_json::json!({"origins": origins})) };
        }
    }
    // SAFETY: created above, freed once.
    unsafe { sapiens_session_free(session) };
    report
}

/// What a host written in Rust does: adapters behind the driven ports, and a poller.
fn through_the_ports(scenario: &Scenario) -> Report {
    let machine = ReplayMachine::new(scenario.clone());
    let ports = Ports {
        processes: Box::new(machine.clone()),
        windows: Box::new(machine.clone()),
        input: Box::new(machine.clone()),
        audio: Box::new(machine.clone()),
        focus: Box::new(machine.clone()),
        network: Box::new(machine.clone()),
        environment: Box::new(machine.clone()),
    };
    let mut poller = Poller::new(Box::new(JudgeSession::new()), ports);
    poller.start();
    let mut report = Report::default();
    while machine.advance() {
        report = poller.tick();
    }
    report
}

#[test]
fn every_scenario_gets_its_expected_verdict_through_the_c_interface() {
    for scenario in scenarios() {
        let failures = scenario.check(&through_the_c_interface(&scenario));
        assert!(failures.is_empty(), "{}:\n  {}", scenario.name, failures.join("\n  "));
    }
}

#[test]
fn every_scenario_gets_its_expected_verdict_through_the_ports() {
    for scenario in scenarios() {
        let failures = scenario.check(&through_the_ports(&scenario));
        assert!(failures.is_empty(), "{}:\n  {}", scenario.name, failures.join("\n  "));
    }
}

#[test]
fn both_ways_in_give_exactly_the_same_report() {
    for scenario in scenarios() {
        assert_eq!(through_the_c_interface(&scenario), through_the_ports(&scenario), "{}", scenario.name);
    }
}

#[test]
fn every_scenario_checks_something() {
    for scenario in scenarios() {
        assert!(!scenario.expect.apps.is_empty(), "{} expects nothing", scenario.name);
        assert!(!scenario.description.is_empty(), "{} has no description", scenario.name);
    }
}

#[test]
fn a_reset_session_behaves_like_a_new_one() {
    let scenario = scenarios().into_iter().find(|scenario| scenario.name == "hidden-overlay-assistant").unwrap();
    let frame = &scenario.frames()[0];
    let request = serde_json::json!({"snapshot": frame.snapshot, "context": frame.context});
    let session = sapiens_session_new();
    // SAFETY: `session` is live until the free below.
    unsafe {
        let first = ask(sapiens_session_observe, session, &request);
        ask(sapiens_session_observe, session, &request);
        sapiens_session_reset(session);
        let after_reset = ask(sapiens_session_observe, session, &request);
        assert_eq!(first, after_reset);
        sapiens_session_free(session);
    }
}

#[test]
fn the_version_is_a_readable_static_string() {
    // SAFETY: the function returns a static NUL-terminated string.
    let version = unsafe { CStr::from_ptr(sapiens_core_version()) }.to_str().unwrap();
    assert_eq!(version, env!("CARGO_PKG_VERSION"));
}
