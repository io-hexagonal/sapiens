// SPDX-License-Identifier: AGPL-3.0-only
#![allow(clippy::unwrap_used, clippy::expect_used, reason = "a test that cannot go on fails there and then")]
use std::ffi::CStr;
use std::path::PathBuf;

use adapter_replay::{ReplayMachine, Scenario};
use sapiens_application::{JudgeSession, Poller, Ports};
use sapiens_core::{
    sapiens_core_version, sapiens_invitation_from_link, sapiens_not_covered_by_the_machine, sapiens_session_begin,
    sapiens_session_conclude, sapiens_session_free, sapiens_session_learn, sapiens_session_new,
    sapiens_session_observe, sapiens_session_restart_rules, sapiens_string_free,
};
use sapiens_domain::{EvidenceThisSecond, SessionReport};
use sapiens_ports::driving::EvidenceSession;

struct Outcome {
    last_second: EvidenceThisSecond,
    concluded: SessionReport,
}

struct OutcomeThroughTheCInterface {
    outcome: Outcome,
    report_as_the_core_wrote_it: String,
}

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

type SessionCall =
    unsafe extern "C" fn(*mut sapiens_ffi::c_interface::SessionHandle, *const u8, usize) -> *mut std::ffi::c_char;

unsafe fn take_text(pointer: *mut std::ffi::c_char) -> String {
    let text = unsafe { CStr::from_ptr(pointer) }.to_str().unwrap().to_owned();
    unsafe { sapiens_string_free(pointer) };
    text
}

unsafe fn take(pointer: *mut std::ffi::c_char) -> serde_json::Value {
    serde_json::from_str(&unsafe { take_text(pointer) }).unwrap()
}

unsafe fn reply_to(
    call: SessionCall,
    session: *mut sapiens_ffi::c_interface::SessionHandle,
    request: &serde_json::Value,
) -> serde_json::Value {
    let bytes = serde_json::to_vec(request).unwrap();
    unsafe { take(call(session, bytes.as_ptr(), bytes.len())) }
}

unsafe fn ask(
    call: SessionCall,
    session: *mut sapiens_ffi::c_interface::SessionHandle,
    request: &serde_json::Value,
    answer_named: &str,
) -> serde_json::Value {
    let mut reply = unsafe { reply_to(call, session, request) };
    assert!(reply.get("error").is_none(), "the core answered with an error: {reply}");
    reply[answer_named].take()
}

fn evidence_in(answer: serde_json::Value) -> EvidenceThisSecond {
    serde_json::from_value(answer).unwrap()
}

fn through_the_c_interface(scenario: &Scenario) -> Outcome {
    through_the_c_interface_keeping_the_report_as_written(scenario).outcome
}

fn through_the_c_interface_keeping_the_report_as_written(scenario: &Scenario) -> OutcomeThroughTheCInterface {
    let session = sapiens_session_new();
    let mut last_second = EvidenceThisSecond::default();
    unsafe {
        let begun = ask(sapiens_session_begin, session, &serde_json::to_value(&scenario.opening).unwrap(), "opening");
        assert_eq!(begun, serde_json::to_value(&scenario.opening).unwrap());
        for frame in scenario.frames() {
            let request = serde_json::json!({"snapshot": frame.snapshot, "environment": frame.environment});
            last_second = evidence_in(ask(sapiens_session_observe, session, &request, "evidenceThisSecond"));
            if !last_second.origins_wanted.is_empty() {
                let origins: serde_json::Map<String, serde_json::Value> = last_second
                    .origins_wanted
                    .iter()
                    .map(|app| (app.clone(), serde_json::to_value(scenario.origin_of(app)).unwrap()))
                    .collect();
                let answers = serde_json::json!({"origins": origins});
                last_second = evidence_in(ask(sapiens_session_learn, session, &answers, "evidenceThisSecond"));
            }
        }
        let closing = serde_json::to_vec(&scenario.closing).unwrap();
        let report_as_the_core_wrote_it = take_text(sapiens_session_conclude(session, closing.as_ptr(), closing.len()));
        let concluded = serde_json::from_str(&report_as_the_core_wrote_it)
            .unwrap_or_else(|refusal| panic!("{}: {refusal}: {report_as_the_core_wrote_it}", scenario.name));
        sapiens_session_free(session);
        OutcomeThroughTheCInterface { outcome: Outcome { last_second, concluded }, report_as_the_core_wrote_it }
    }
}

fn through_the_ports(scenario: &Scenario) -> Outcome {
    let machine = ReplayMachine::new(scenario);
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
    let mut poller = Poller::new(Box::new(JudgeSession::new()), ports);
    poller.begin(scenario.opening.clone(), machine.time_it_has_run()).unwrap();
    let mut last_second = EvidenceThisSecond::default();
    while machine.advance() {
        last_second = poller.tick(machine.time_it_has_run());
    }
    let concluded = poller.conclude(scenario.closing.clone()).unwrap();
    Outcome { last_second, concluded }
}

#[test]
fn every_scenario_gets_its_expected_evidence_through_the_c_interface() {
    for scenario in scenarios() {
        let failures = scenario.check_evidence_this_second(&through_the_c_interface(&scenario).last_second);
        assert!(failures.is_empty(), "{}:\n  {}", scenario.name, failures.join("\n  "));
    }
}

#[test]
fn every_scenario_gets_its_expected_evidence_through_the_ports() {
    for scenario in scenarios() {
        let failures = scenario.check_evidence_this_second(&through_the_ports(&scenario).last_second);
        assert!(failures.is_empty(), "{}:\n  {}", scenario.name, failures.join("\n  "));
    }
}

#[test]
fn both_ways_in_give_exactly_the_same_report() {
    for scenario in scenarios() {
        let (foreign, native) = (through_the_c_interface(&scenario), through_the_ports(&scenario));
        assert_eq!(foreign.last_second, native.last_second, "{}", scenario.name);
        assert_eq!(foreign.concluded, native.concluded, "{}", scenario.name);
    }
}

#[test]
fn the_reply_to_conclude_is_the_report_itself_in_the_bytes_the_core_writes_a_report_in() {
    for scenario in scenarios() {
        let foreign = through_the_c_interface_keeping_the_report_as_written(&scenario);
        let native = through_the_ports(&scenario);
        assert_eq!(
            foreign.report_as_the_core_wrote_it,
            sapiens_ffi::documents::session_report_document(&native.concluded).unwrap(),
            "{}",
            scenario.name
        );
        let read_back: SessionReport = serde_json::from_str(&foreign.report_as_the_core_wrote_it).unwrap();
        assert_eq!(
            serde_json::to_string(&read_back).unwrap(),
            foreign.report_as_the_core_wrote_it,
            "{}: reading the report and writing it again changes nothing",
            scenario.name
        );
    }
}

#[test]
fn every_scenario_concludes_with_its_expected_report_through_the_c_interface() {
    for scenario in scenarios() {
        let failures = scenario.check_session_report(&through_the_c_interface(&scenario).concluded);
        assert!(failures.is_empty(), "{}:\n  {}", scenario.name, failures.join("\n  "));
    }
}

#[test]
fn every_scenario_concludes_with_its_expected_report_through_the_ports() {
    for scenario in scenarios() {
        let failures = scenario.check_session_report(&through_the_ports(&scenario).concluded);
        assert!(failures.is_empty(), "{}:\n  {}", scenario.name, failures.join("\n  "));
    }
}

#[test]
fn the_concluded_report_of_a_session_carries_every_finding_and_every_fact_of_the_last_second() {
    let sessions: Vec<_> = scenarios().into_iter().filter(|scenario| !scenario.opening.is_rehearsal()).collect();
    assert!(sessions.len() >= 9, "{} scenarios run as a session", sessions.len());
    for scenario in sessions {
        let outcome = through_the_c_interface(&scenario);
        for app in &outcome.last_second.apps {
            let concluded = outcome.concluded.apps.iter().find(|concluded| concluded.name == app.name);
            let is_left_out = app.finding.is_none() && scenario.origin_of(&app.name).is_part_of_the_operating_system;
            let Some(concluded) = concluded else {
                assert!(is_left_out, "{}: {} is not in the report", scenario.name, app.name);
                continue;
            };
            assert_eq!(
                concluded.finding.as_ref().map(|found| found.level),
                app.finding.as_ref().map(|found| found.level),
                "{}: {}",
                scenario.name,
                app.name
            );
            let facts_concluded: Vec<&str> =
                concluded.finding.iter().flat_map(|found| &found.evidence).map(|line| line.seen.as_str()).collect();
            for line in app.finding.iter().flat_map(|found| &found.evidence) {
                assert!(
                    facts_concluded.contains(&line.seen.as_str()),
                    "{}: {} lost \"{}\"",
                    scenario.name,
                    app.name,
                    line.seen
                );
            }
            assert_eq!(concluded.usage_at_the_end, app.usage, "{}: {}", scenario.name, app.name);
        }
    }
}

#[test]
fn the_concluded_report_of_a_rehearsal_carries_no_finding_and_no_icon_whatever_was_found() {
    let rehearsals: Vec<_> = scenarios().into_iter().filter(|scenario| scenario.opening.is_rehearsal()).collect();
    let mut findings_left_out = 0;
    for scenario in rehearsals {
        let outcome = through_the_c_interface(&scenario);
        findings_left_out += outcome.last_second.apps.iter().filter(|app| app.finding.is_some()).count();
        for app in &outcome.concluded.apps {
            assert_eq!((&app.finding, &app.icon), (&None, &None), "{}: {}", scenario.name, app.name);
        }
    }
    assert!(findings_left_out > 0, "no rehearsal found anything, so nothing was left out");
}

#[test]
fn the_concluded_report_of_a_rehearsal_carries_no_camera_or_microphone_line_whatever_devices_were_in_use() {
    let rehearsals: Vec<_> = scenarios().into_iter().filter(|scenario| scenario.opening.is_rehearsal()).collect();
    let mut rehearsals_on_a_device = 0;
    for scenario in rehearsals {
        let is_on_a_device = scenario.frames().iter().any(|frame| {
            !frame.snapshot.sound_inputs.is_empty()
                || frame.snapshot.cameras.iter().any(|camera| camera.is_in_use == Some(true))
        });
        rehearsals_on_a_device += usize::from(is_on_a_device);
        let stated = through_the_c_interface(&scenario).concluded.camera_and_microphone.unwrap();
        assert!(stated.states_nothing(), "{}: {stated:?}", scenario.name);
    }
    assert!(rehearsals_on_a_device > 0, "no rehearsal had a camera or microphone device, so nothing was left out");
}

#[test]
fn no_scenario_gets_an_app_finding_or_a_flag_from_a_camera_or_sound_input() {
    let mut scenarios_on_a_device = 0;
    for scenario in scenarios() {
        let has_devices = |snapshot: &sapiens_domain::SecondSnapshot| {
            !snapshot.sound_inputs.is_empty() || !snapshot.cameras.is_empty()
        };
        if !scenario.frames().iter().any(|frame| has_devices(&frame.snapshot)) {
            continue;
        }
        scenarios_on_a_device += 1;
        let mut without_devices = scenario.clone();
        for step in &mut without_devices.steps {
            step.snapshot.sound_inputs.clear();
            step.snapshot.cameras.clear();
        }
        let (with, without) = (through_the_c_interface(&scenario), through_the_c_interface(&without_devices));
        assert_eq!(with.last_second, without.last_second, "{}", scenario.name);
        assert_eq!(with.concluded.apps, without.concluded.apps, "{}", scenario.name);
    }
    assert!(scenarios_on_a_device >= 4, "{scenarios_on_a_device} scenarios carry a camera or microphone device");
}

#[test]
fn the_report_of_a_session_reads_as_the_format_specifies() {
    let scenario =
        scenarios().into_iter().find(|scenario| scenario.name == "policy-ai-allowed-hidden-assistant").unwrap();
    let report = serde_json::to_value(through_the_c_interface(&scenario).concluded).unwrap();
    assert_eq!(report["version"], 3);
    let a_sound_input_of_an_unread_kind = serde_json::json!({
        "seen": "Used a microphone that could not be identified",
        "measure": "30s",
        "note": "Whether it is a software microphone is not known."
    });
    assert_eq!(
        report["cameraAndMicrophone"],
        serde_json::json!({
            "cameras": [],
            "soundInputs": [
                {"app": "Helper", "lines": [a_sound_input_of_an_unread_kind.clone()]},
                {"app": "Meeting", "lines": [a_sound_input_of_an_unread_kind]}
            ],
            "programsByName": [],
            "finding": null
        }),
        "no camera was listed, so that none was in use is not said, and no sound input was listed for an app that \
         listened"
    );
    assert_eq!(
        report["notCovered"],
        serde_json::json!([
            {"what": "Cameras", "detail": "No camera was found on this computer, so whether one was on is not known."},
            {
                "what": "A microphone of an app",
                "detail": "What it is could not be read for 30s, so whether it is a software microphone is not known."
            }
        ])
    );
    assert_eq!(report["invitation"]["policy"], "allowed");
    assert_eq!(report["session"]["startedAt"], "2026-12-04T10:02:11Z");
    assert_eq!(report["session"]["endedAt"], "2026-12-04T10:45:00Z");
    assert_eq!(report["session"]["endedBy"], "schedule");
    assert_eq!(report["session"]["isRehearsal"], false);
    assert_eq!(report["session"]["secondsCovered"], 30);
    assert_eq!(report["timeline"], serde_json::json!([{"app": "Editor", "fromSecond": 0, "toSecond": 30}]));
    let helper = report["apps"].as_array().unwrap().iter().find(|app| app["name"] == "Helper").unwrap();
    assert_eq!(helper["usageAtTheEnd"], "passiveUse");
    assert_eq!(helper["usageAtTheEndLabel"], "In passive use");
    assert_eq!(
        helper["secondsByUsage"],
        serde_json::json!([{"usage": "passiveUse", "label": "In passive use", "seconds": 30}])
    );
    assert_eq!(helper["microphoneSeconds"], 30);
    assert_eq!(helper["finding"]["level"], "hiddenAssistant");
    assert_eq!(helper["finding"]["label"], "Likely hidden AI assistant");
    assert_eq!(helper["finding"]["isWithinPolicy"], false);
    let evidence = helper["finding"]["evidence"].as_array().unwrap();
    assert!(
        evidence.contains(&serde_json::json!({"seen": "Contacted listed AI services", "measure": null, "services": ["Deepgram", "OpenAI"]}))
    );
    assert!(
        evidence.contains(&serde_json::json!({"seen": "Not signed by any developer", "measure": null, "services": []}))
    );
    let editor = report["apps"].as_array().unwrap().iter().find(|app| app["name"] == "Editor").unwrap();
    assert_eq!(editor["finding"], serde_json::Value::Null);
    assert_eq!(editor["microphoneSeconds"], 0);
}

#[test]
fn every_report_read_in_the_wording_shared_with_the_site_and_the_app_is_the_one_its_scenario_gives_today() {
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("../../../fixtures/wording/report-readings.json")).unwrap();
    let readings = fixture["readings"].as_array().unwrap();
    assert!(!readings.is_empty(), "the readings are missing");
    let scenarios = scenarios();
    for reading in readings {
        let name = reading["scenario"].as_str().unwrap();
        let scenario = scenarios.iter().find(|scenario| scenario.name == name);
        let scenario = scenario.unwrap_or_else(|| panic!("there is no scenario named {name}"));
        let written = through_the_c_interface_keeping_the_report_as_written(scenario).report_as_the_core_wrote_it;
        let today: serde_json::Value = serde_json::from_str(&written).unwrap();
        assert_eq!(
            reading["report"], today,
            "{name}: the report read is stale; the core writes it today as\n{written}"
        );
    }
}

#[test]
fn a_session_cannot_be_concluded_through_the_c_interface_before_it_is_begun_or_twice() {
    let scenario = scenarios().into_iter().find(|scenario| scenario.name == "ai-in-the-open").unwrap();
    let closing = serde_json::to_value(&scenario.closing).unwrap();
    let session = sapiens_session_new();
    unsafe {
        let not_begun = reply_to(sapiens_session_conclude, session, &closing);
        assert!(not_begun["error"].as_str().unwrap().contains("no session was begun"), "{not_begun}");
        let opening = serde_json::to_value(&scenario.opening).unwrap();
        assert!(reply_to(sapiens_session_begin, session, &opening)["opening"].is_object());
        assert_eq!(reply_to(sapiens_session_conclude, session, &closing)["version"], 3);
        assert!(reply_to(sapiens_session_conclude, session, &closing)["error"].is_string(), "it is over");
        sapiens_session_free(session);
    }
}

#[test]
fn a_session_is_not_concluded_through_the_c_interface_while_an_origin_is_wanted() {
    let scenario = scenarios().into_iter().find(|scenario| scenario.name == "hidden-overlay-assistant").unwrap();
    let frame = &scenario.frames()[0];
    let session = sapiens_session_new();
    unsafe {
        reply_to(sapiens_session_begin, session, &serde_json::to_value(&scenario.opening).unwrap());
        let request = serde_json::json!({"snapshot": frame.snapshot, "environment": frame.environment});
        let evidence = evidence_in(ask(sapiens_session_observe, session, &request, "evidenceThisSecond"));
        assert!(evidence.origins_wanted.contains(&"Helper".to_string()));
        let closing = serde_json::to_value(&scenario.closing).unwrap();
        let refused = reply_to(sapiens_session_conclude, session, &closing);
        assert!(refused["error"].as_str().unwrap().contains("Helper"), "{refused}");

        let origins: serde_json::Map<String, serde_json::Value> =
            evidence.origins_wanted.iter().map(|app| (app.clone(), serde_json::json!({}))).collect();
        reply_to(sapiens_session_learn, session, &serde_json::json!({"origins": origins}));
        assert_eq!(reply_to(sapiens_session_conclude, session, &closing)["version"], 3);
        sapiens_session_free(session);
    }
}

#[test]
fn begin_and_conclude_refuse_unknown_fields_and_null_pointers_through_the_c_interface() {
    let session = sapiens_session_new();
    unsafe {
        let misspelt = serde_json::json!({"invitation": null, "startedAt": "2026-12-04T10:00:00Z", "rehearsal": true});
        assert!(reply_to(sapiens_session_begin, session, &misspelt)["error"].as_str().unwrap().contains("rehearsal"));
        let misspelt = serde_json::json!({"endedAt": "2026-12-04T10:45:00Z", "endedBy": "schedule",
            "writtenBy": {"version": "0.1", "build": "1"}, "by": "x"});
        assert!(reply_to(sapiens_session_conclude, session, &misspelt)["error"].is_string());
        assert!(take(sapiens_session_begin(std::ptr::null_mut(), std::ptr::null(), 0))["error"].is_string());
        assert!(take(sapiens_session_begin(session, std::ptr::null(), 0))["error"].is_string());
        assert!(take(sapiens_session_conclude(std::ptr::null_mut(), std::ptr::null(), 0))["error"].is_string());
        assert!(take(sapiens_session_conclude(session, std::ptr::null(), 0))["error"].is_string());
        sapiens_session_free(session);
    }
}

#[test]
fn an_invitation_is_read_from_its_link_through_the_c_interface() {
    let scenario = scenarios().into_iter().find(|scenario| scenario.name == "policy-ai-allowed").unwrap();
    let invitation = scenario.opening.invitation().unwrap();
    let link = adapter_replay::invitation_links::link_that_opens_the_app(invitation).unwrap();
    let read = |request: &serde_json::Value| {
        let bytes = serde_json::to_vec(request).unwrap();
        unsafe { take(sapiens_invitation_from_link(bytes.as_ptr(), bytes.len())) }
    };
    assert_eq!(read(&serde_json::json!({"link": link}))["invitation"], serde_json::to_value(invitation).unwrap());
    assert_eq!(read(&serde_json::json!({"link": "sapiens://invite/AAAA"}))["refusal"]["reason"], "unreadable");
    assert!(read(&serde_json::json!({"href": link}))["error"].is_string());
    assert!(unsafe { take(sapiens_invitation_from_link(std::ptr::null(), 0)) }["error"].is_string());
}

#[test]
fn what_the_machine_leaves_uncovered_is_read_through_the_c_interface() {
    let environment = serde_json::json!({
        "canReadKeyboardFocus": true, "canCountInput": true, "canReadWhetherWindowsHideFromCapture": false, "canReadSoundInputs": true, "canReadCameras": true, "displayCount": 1,
        "isMirrored": true, "isVirtualMachine": false
    });
    let bytes = serde_json::to_vec(&serde_json::json!({"environment": environment})).unwrap();
    let reply = unsafe { take(sapiens_not_covered_by_the_machine(bytes.as_ptr(), bytes.len())) };
    assert_eq!(reply["notCovered"][0]["what"], "Display mirroring");
    assert!(unsafe { take(sapiens_not_covered_by_the_machine(std::ptr::null(), 0)) }["error"].is_string());
}

#[test]
fn every_scenario_checks_something() {
    for scenario in scenarios() {
        assert!(!scenario.expect.apps.is_empty(), "{} expects nothing", scenario.name);
        assert!(!scenario.description.is_empty(), "{} has no description", scenario.name);
    }
}

fn restarted_halfway_through_the_c_interface(scenario: &Scenario) -> SessionReport {
    let frames = scenario.frames();
    let session = sapiens_session_new();
    unsafe {
        ask(sapiens_session_begin, session, &serde_json::to_value(&scenario.opening).unwrap(), "opening");
        for (second, frame) in frames.iter().enumerate() {
            if second == frames.len() / 2 {
                sapiens_session_restart_rules(session);
            }
            let request = serde_json::json!({"snapshot": frame.snapshot, "environment": frame.environment});
            let evidence = evidence_in(ask(sapiens_session_observe, session, &request, "evidenceThisSecond"));
            if !evidence.origins_wanted.is_empty() {
                let origins: serde_json::Map<String, serde_json::Value> = evidence
                    .origins_wanted
                    .iter()
                    .map(|app| (app.clone(), serde_json::to_value(scenario.origin_of(app)).unwrap()))
                    .collect();
                ask(sapiens_session_learn, session, &serde_json::json!({"origins": origins}), "evidenceThisSecond");
            }
        }
        let closing = serde_json::to_vec(&scenario.closing).unwrap();
        let report = take(sapiens_session_conclude(session, closing.as_ptr(), closing.len()));
        sapiens_session_free(session);
        serde_json::from_value(report).unwrap()
    }
}

fn restarted_halfway_through_the_port(scenario: &Scenario) -> SessionReport {
    let frames = scenario.frames();
    let mut session = JudgeSession::new();
    session.begin(scenario.opening.clone());
    for (second, frame) in frames.iter().enumerate() {
        if second == frames.len() / 2 {
            session.restart_rules();
        }
        let evidence = session.observe(&frame.snapshot, &frame.environment);
        if !evidence.origins_wanted.is_empty() {
            session.learn(evidence.origins_wanted.iter().map(|app| (app.clone(), scenario.origin_of(app))).collect());
        }
    }
    session.conclude(scenario.closing.clone()).unwrap()
}

#[test]
fn restarting_the_rules_halfway_gives_the_same_report_both_ways_in_and_says_what_was_lost() {
    for scenario in scenarios() {
        let through_the_c_interface = restarted_halfway_through_the_c_interface(&scenario);
        assert_eq!(through_the_c_interface, restarted_halfway_through_the_port(&scenario), "{}", scenario.name);
        assert_eq!(through_the_c_interface.not_covered[0].what, "The evidence rules", "{}", scenario.name);
        let seconds = scenario.frames().len() as u64;
        assert_eq!(through_the_c_interface.session.seconds_covered, seconds - seconds / 2, "{}", scenario.name);
    }
}

#[test]
fn the_version_is_a_readable_static_string() {
    let version = unsafe { CStr::from_ptr(sapiens_core_version()) }.to_str().unwrap();
    assert_eq!(version, env!("CARGO_PKG_VERSION"));
}
