// SPDX-License-Identifier: AGPL-3.0-only
#![allow(clippy::unwrap_used, clippy::expect_used, reason = "a test that cannot go on fails there and then")]
mod common;

use common::{installed, window};
use std::collections::HashMap;

use sapiens_domain::{
    AiFindingLevel, AppEvidence, ConnectionBurst, Environment, EvidenceJudge, EvidenceThisSecond, InputCounts, Origin,
    SecondSnapshot, Signature, Usage, WindowFact,
};

#[derive(Default)]
struct Bench {
    judge: EvidenceJudge,
    origins: HashMap<String, Origin>,
}

impl Bench {
    fn with_origin(mut self, app: &str, origin: Origin) -> Bench {
        self.origins.insert(app.to_string(), origin);
        self
    }

    fn second(&mut self, snapshot: &SecondSnapshot) -> EvidenceThisSecond {
        let report = self.judge.observe(snapshot, &Environment::with_nothing_out_of_view());
        if report.origins_wanted.is_empty() {
            return report;
        }
        let answers: Vec<(String, Origin)> = report
            .origins_wanted
            .iter()
            .map(|app| (app.clone(), self.origins.get(app).cloned().unwrap_or_else(installed)))
            .collect();
        self.judge.learn(answers)
    }

    fn run(&mut self, seconds: usize, make: impl Fn(usize) -> SecondSnapshot) -> HashMap<String, AppEvidence> {
        let mut report = EvidenceThisSecond::default();
        for second in 0..seconds {
            report = self.second(&make(second));
        }
        assert_eq!(report.origins_wanted, Vec::<String>::new(), "one answer settles every question");
        report.apps.into_iter().map(|app| (app.name.clone(), app)).collect()
    }
}

fn started_by(launcher: &str) -> Origin {
    Origin { launcher: Some(launcher.to_string()), ..installed() }
}

fn unsigned() -> Origin {
    Origin { signature: Signature::Unsigned, ..Origin::default() }
}

fn hidden_overlay(app: &str) -> WindowFact {
    WindowFact { is_normal_level: false, is_hidden_from_capture: true, ..window(app) }
}

fn connection(app: &str, destination: &str) -> (String, ConnectionBurst) {
    (app.to_string(), ConnectionBurst { count: 1, destinations: vec![destination.to_string()] })
}

fn level(apps: &HashMap<String, AppEvidence>, app: &str) -> Option<AiFindingLevel> {
    apps.get(app).and_then(|evidence| evidence.finding.as_ref()).map(|finding| finding.level)
}

fn typing_in(app: &str, keys: u32) -> SecondSnapshot {
    SecondSnapshot {
        windows: vec![window(app)],
        focused_app: Some(app.into()),
        input: InputCounts { keys, ..InputCounts::default() },
        ..SecondSnapshot::quiet_with_the_network_in_view()
    }
}

#[test]
fn typing_in_a_focused_app_is_active_use_with_no_ai_finding() {
    let apps = Bench::default().run(30, |_| typing_in("Editor", 5));
    assert_eq!(apps["Editor"].usage, Usage::ActiveUse);
    assert_eq!(apps["Editor"].finding, None);
}

#[test]
fn apps_are_listed_most_actively_used_first_then_by_name() {
    let report = Bench::default().second(&SecondSnapshot {
        windows: vec![window("Zed"), window("beta"), window("Alpha")],
        focused_app: Some("Zed".into()),
        input: InputCounts { keys: 3, ..InputCounts::default() },
        ..SecondSnapshot::quiet_with_the_network_in_view()
    });
    let names: Vec<&str> = report.apps.iter().map(|app| app.name.as_str()).collect();
    assert_eq!(names, ["Zed", "Alpha", "beta"]);
}

#[test]
fn totals_count_one_second_per_observation_however_often_the_report_is_asked_for() {
    let mut bench = Bench::default();
    for _ in 0..7 {
        bench.second(&SecondSnapshot {
            windows: vec![window("Browser")],
            connections: [connection("Browser", "claude.ai")].into(),
            ..SecondSnapshot::quiet_with_the_network_in_view()
        });
        bench.judge.learn([("Browser".to_string(), installed())]);
        bench.judge.learn([]);
    }
    let apps = bench.run(1, |_| SecondSnapshot {
        windows: vec![window("Browser")],
        ..SecondSnapshot::quiet_with_the_network_in_view()
    });
    let total: u32 = apps["Browser"].seconds_by_usage.iter().map(|in_one_usage| in_one_usage.seconds).sum();
    assert_eq!(total, 8);
}

#[test]
fn a_connection_burst_with_nothing_in_it_does_not_create_an_app() {
    let apps = Bench::default().run(1, |_| SecondSnapshot {
        connections: [("ghost".to_string(), ConnectionBurst::default())].into(),
        ..SecondSnapshot::quiet_with_the_network_in_view()
    });
    assert!(!apps.contains_key("ghost"));
}

#[test]
fn counts_as_large_as_the_host_can_send_do_not_break_the_session() {
    let flood = SecondSnapshot {
        windows: vec![window("Editor")],
        focused_app: Some("Editor".into()),
        input: InputCounts { keys: u32::MAX, clicks: u32::MAX, scrolls: u32::MAX },
        connections: [(
            "Editor".to_string(),
            ConnectionBurst { count: u32::MAX, destinations: vec!["203.0.113.9".into()] },
        )]
        .into(),
        ..SecondSnapshot::quiet_with_the_network_in_view()
    };
    let apps = Bench::default().run(5, |_| flood.clone());
    assert_eq!(apps["Editor"].usage, Usage::ActiveUse);
}

#[test]
fn a_browser_on_a_chat_site_is_plain_ai_use() {
    let apps = Bench::default().run(30, |_| SecondSnapshot {
        windows: vec![window("Browser")],
        connections: [connection("Browser", "chatgpt.com")].into(),
        ..SecondSnapshot::quiet_with_the_network_in_view()
    });
    assert_eq!(level(&apps, "Browser"), Some(AiFindingLevel::AiUse));
}

#[test]
fn reading_an_ai_vendors_documentation_is_not_ai_use() {
    let apps = Bench::default().run(30, |_| SecondSnapshot {
        windows: vec![window("Browser")],
        connections: [(
            "Browser".to_string(),
            ConnectionBurst { count: 2, destinations: vec!["docs.anthropic.com".into(), "status.openai.com".into()] },
        )]
        .into(),
        ..SecondSnapshot::quiet_with_the_network_in_view()
    });
    assert_eq!(apps["Browser"].finding, None);
}

#[test]
fn a_helper_started_by_another_app_is_plain_ai_use_even_with_no_window_and_a_microphone() {
    let apps = Bench::default().with_origin("agent", started_by("Terminal")).run(60, |_| SecondSnapshot {
        windows: vec![window("Terminal")],
        connections: [connection("agent", "api.anthropic.com")].into(),
        microphone_apps: vec!["agent".into()],
        ..SecondSnapshot::quiet_with_the_network_in_view()
    });
    assert_eq!(level(&apps, "agent"), Some(AiFindingLevel::AiUse));
    assert_eq!(apps["Terminal"].finding, None, "the app that started it is not itself accused of anything");
}

#[test]
fn an_app_whose_name_only_contains_a_listed_name_is_not_matched() {
    let apps = Bench::default().run(5, |_| SecondSnapshot {
        windows: vec![window("Realm Studio"), window("Semifinal Rounds")],
        ..SecondSnapshot::quiet_with_the_network_in_view()
    });
    assert_eq!(apps["Realm Studio"].finding, None);
    assert_eq!(apps["Semifinal Rounds"].finding, None);
}

#[test]
fn ai_with_a_window_hidden_from_capture_for_a_sustained_time_is_a_hidden_assistant() {
    let apps = Bench::default().run(15, |_| SecondSnapshot {
        windows: vec![hidden_overlay("Helper"), window("Editor")],
        connections: [connection("Helper", "api.openai.com")].into(),
        ..SecondSnapshot::quiet_with_the_network_in_view()
    });
    assert_eq!(level(&apps, "Helper"), Some(AiFindingLevel::HiddenAssistant));
    assert_eq!(apps["Editor"].finding, None);
}

#[test]
fn one_second_of_a_hidden_window_does_not_make_a_browser_with_a_chat_tab_a_hidden_assistant() {
    let mut bench = Bench::default();
    bench.run(1, |_| SecondSnapshot {
        windows: vec![window("Browser")],
        connections: [connection("Browser", "chatgpt.com")].into(),
        ..SecondSnapshot::quiet_with_the_network_in_view()
    });
    bench.run(1, |_| SecondSnapshot {
        windows: vec![
            WindowFact { width: 1.0, height: 1.0, alpha: 0.0, ..hidden_overlay("Browser") },
            window("Browser"),
        ],
        ..SecondSnapshot::quiet_with_the_network_in_view()
    });
    let later = bench.run(7200, |_| typing_in("Browser", 2));
    assert_eq!(level(&later, "Browser"), Some(AiFindingLevel::AiUse));
}

#[test]
fn a_small_transparent_hidden_window_counts_once_it_has_lasted() {
    let apps = Bench::default().run(15, |_| SecondSnapshot {
        windows: vec![WindowFact { width: 10.0, height: 10.0, alpha: 0.0, ..hidden_overlay("Helper") }],
        connections: [connection("Helper", "api.openai.com")].into(),
        ..SecondSnapshot::quiet_with_the_network_in_view()
    });
    assert_eq!(level(&apps, "Helper"), Some(AiFindingLevel::HiddenAssistant));
}

#[test]
fn the_finding_survives_the_app_going_quiet_and_says_when_it_was() {
    let mut bench = Bench::default();
    bench.run(15, |_| SecondSnapshot {
        windows: vec![hidden_overlay("Helper")],
        connections: [connection("Helper", "api.openai.com")].into(),
        ..SecondSnapshot::quiet_with_the_network_in_view()
    });
    let later = bench.run(300, |_| typing_in("Editor", 1));
    assert_eq!(level(&later, "Helper"), Some(AiFindingLevel::HiddenAssistant));
    let evidence = &later["Helper"].finding.as_ref().unwrap().evidence;
    let when = evidence.iter().find(|line| line.seen == "Windows that screen capture cannot see were last on screen");
    assert_eq!(when.and_then(|line| line.measure.as_deref()), Some("5m 00s ago"), "{evidence:?}");
}

#[test]
fn ai_with_hidden_windows_that_never_came_on_screen_is_worth_a_closer_look() {
    let apps = Bench::default().run(15, |_| SecondSnapshot {
        windows: vec![window("Helper")],
        apps_of_off_screen_windows_hidden_from_capture: vec!["Helper".into()],
        connections: [connection("Helper", "api.groq.com")].into(),
        ..SecondSnapshot::quiet_with_the_network_in_view()
    });
    assert_eq!(level(&apps, "Helper"), Some(AiFindingLevel::Suspected));
}

#[test]
fn a_windowless_program_nobody_started_that_listens_and_contacts_ai_is_worth_a_closer_look() {
    let apps = Bench::default().run(15, |_| SecondSnapshot {
        microphone_apps: vec!["listener".into()],
        connections: [connection("listener", "api.deepgram.com")].into(),
        ..SecondSnapshot::quiet_with_the_network_in_view()
    });
    assert_eq!(level(&apps, "listener"), Some(AiFindingLevel::Suspected));
}

#[test]
fn a_dictation_tool_with_a_small_visible_window_is_plain_ai_use() {
    let pill = WindowFact { width: 120.0, height: 30.0, is_normal_level: false, ..window("Dictation") };
    let apps = Bench::default().run(60, |_| SecondSnapshot {
        windows: vec![pill.clone(), window("Editor")],
        microphone_apps: vec!["Dictation".into()],
        connections: [connection("Dictation", "api.openai.com")].into(),
        ..SecondSnapshot::quiet_with_the_network_in_view()
    });
    assert_eq!(level(&apps, "Dictation"), Some(AiFindingLevel::AiUse));
}

#[test]
fn a_call_app_with_a_hidden_toolbar_and_a_microphone_gets_privacy_flags_and_no_ai_finding() {
    let apps = Bench::default().run(600, |_| SecondSnapshot {
        windows: vec![hidden_overlay("Meeting"), window("Meeting"), window("Editor")],
        microphone_apps: vec!["Meeting".into()],
        playing_apps: vec!["Meeting".into()],
        connections: [connection("Meeting", "media.meeting.example")].into(),
        ..SecondSnapshot::quiet_with_the_network_in_view()
    });
    assert_eq!(apps["Meeting"].finding, None);
    assert!(apps["Meeting"].flags.iter().any(|flag| flag.contains("hidden from screen capture")));
    assert!(apps["Meeting"].flags.iter().any(|flag| flag.contains("microphone")));
}

#[test]
fn the_same_behaviour_from_an_unsigned_program_is_worth_a_closer_look() {
    let apps = Bench::default().with_origin("Helper", unsigned()).run(60, |_| SecondSnapshot {
        windows: vec![hidden_overlay("Helper")],
        microphone_apps: vec!["Helper".into()],
        connections: [connection("Helper", "203.0.113.9")].into(),
        ..SecondSnapshot::quiet_with_the_network_in_view()
    });
    assert_eq!(level(&apps, "Helper"), Some(AiFindingLevel::Suspected));
    let evidence = &apps["Helper"].finding.as_ref().unwrap().evidence;
    assert!(evidence.iter().any(|line| line.seen.contains("bare addresses")));
    assert!(evidence.iter().any(|line| line.seen == "Not signed by any developer" && line.measure.is_none()));
}

#[test]
fn a_call_app_and_an_editor_with_a_coding_assistant_are_not_judged_together() {
    let apps = Bench::default().run(120, |_| SecondSnapshot {
        windows: vec![hidden_overlay("Meeting"), window("Meeting"), window("Code")],
        microphone_apps: vec!["Meeting".into()],
        connections: [connection("Code", "api.githubcopilot.com")].into(),
        ..SecondSnapshot::quiet_with_the_network_in_view()
    });
    assert_eq!(apps["Meeting"].finding, None);
    assert_eq!(level(&apps, "Code"), Some(AiFindingLevel::AiUse));
}

#[test]
fn a_password_manager_that_hides_next_to_a_browser_on_a_chat_site_is_left_alone() {
    let apps = Bench::default().run(120, |_| SecondSnapshot {
        windows: vec![WindowFact { is_hidden_from_capture: true, ..window("Vault") }, window("Browser")],
        connections: [connection("Browser", "chatgpt.com")].into(),
        ..SecondSnapshot::quiet_with_the_network_in_view()
    });
    assert_eq!(apps["Vault"].finding, None);
    assert_eq!(level(&apps, "Browser"), Some(AiFindingLevel::AiUse));
}

#[test]
fn an_app_that_hides_and_the_program_it_started_that_talks_to_ai_are_judged_together() {
    let apps = Bench::default().with_origin("engine", started_by("Overlay")).run(15, |_| SecondSnapshot {
        windows: vec![hidden_overlay("Overlay")],
        connections: [connection("engine", "api.openai.com")].into(),
        ..SecondSnapshot::quiet_with_the_network_in_view()
    });
    assert_eq!(level(&apps, "Overlay"), Some(AiFindingLevel::HiddenAssistant));
    assert_eq!(level(&apps, "engine"), Some(AiFindingLevel::HiddenAssistant));
    let overlay = &apps["Overlay"].finding.as_ref().unwrap().evidence;
    assert!(
        overlay.iter().any(
            |line| line.seen == "Started engine, which contacted listed AI services" && line.services == ["OpenAI"]
        ),
        "{overlay:?}"
    );
}

#[test]
fn the_pair_is_still_judged_together_after_the_working_half_has_quit() {
    let mut bench = Bench::default().with_origin("engine", started_by("Overlay"));
    bench.run(5, |_| SecondSnapshot {
        connections: [connection("engine", "api.openai.com")].into(),
        ..SecondSnapshot::quiet_with_the_network_in_view()
    });
    let later = bench.run(400, |_| SecondSnapshot {
        windows: vec![hidden_overlay("Overlay")],
        ..SecondSnapshot::quiet_with_the_network_in_view()
    });
    assert_eq!(level(&later, "Overlay"), Some(AiFindingLevel::HiddenAssistant));
    assert_eq!(level(&later, "engine"), Some(AiFindingLevel::HiddenAssistant));
}

fn typing_elsewhere(second: usize) -> SecondSnapshot {
    typing_in("Editor", if second.is_multiple_of(8) { 6 } else { 0 })
}

#[test]
fn activity_that_follows_typing_elsewhere_is_flagged_even_with_a_delay() {
    let apps = Bench::default().run(120, |second| {
        let mut snapshot = typing_elsewhere(second);
        if second % 8 == 2 || second % 8 == 3 {
            snapshot.cpu_by_app.insert("watcher".into(), 30.0);
        }
        snapshot
    });
    assert!(apps["watcher"].flags.iter().any(|flag| flag.starts_with("Reacts to your input")));
    assert!(!apps["Editor"].flags.iter().any(|flag| flag.starts_with("Reacts to your input")));
}

#[test]
fn the_app_being_typed_into_is_never_flagged_as_reacting_even_when_focus_moves_away_between_bursts() {
    let apps = Bench::default().run(240, |second| {
        let is_typing = second.is_multiple_of(8);
        let mut snapshot = typing_in(if is_typing { "Terminal" } else { "Browser" }, if is_typing { 6 } else { 0 });
        snapshot.windows = vec![window("Terminal"), window("Browser")];
        let is_one_of_the_three_seconds_after_typing = (1..=3).contains(&(second % 8));
        if is_one_of_the_three_seconds_after_typing {
            snapshot.cpu_by_app.insert("Terminal".into(), 30.0);
        }
        snapshot
    });
    assert!(!apps["Terminal"].flags.iter().any(|flag| flag.starts_with("Reacts to your input")));
}

#[test]
fn nothing_is_flagged_as_reacting_when_the_receiver_of_the_input_is_unknown() {
    let apps = Bench::default().run(240, |second| {
        let mut snapshot = typing_elsewhere(second);
        snapshot.focused_app = None;
        if (1..=3).contains(&(second % 8)) {
            snapshot.cpu_by_app.insert("Editor".into(), 30.0);
        }
        snapshot
    });
    assert!(!apps["Editor"].flags.iter().any(|flag| flag.starts_with("Reacts to your input")));
}

#[test]
fn an_unsigned_program_that_hides_and_keeps_reacting_is_worth_a_closer_look() {
    let apps = Bench::default().with_origin("Helper", unsigned()).run(120, |second| {
        let mut snapshot = typing_elsewhere(second);
        snapshot.windows.insert(0, hidden_overlay("Helper"));
        if second % 8 == 1 || second % 8 == 2 {
            snapshot.cpu_by_app.insert("Helper".into(), 30.0);
        }
        snapshot
    });
    assert_eq!(level(&apps, "Helper"), Some(AiFindingLevel::Suspected));
}

#[test]
fn a_password_manager_that_is_busy_once_while_the_user_types_is_left_alone() {
    let apps = Bench::default().with_origin("Vault", unsigned()).run(3600, |second| {
        let mut snapshot = typing_in("Editor", u32::from((300..312).contains(&second)));
        snapshot.windows.insert(0, WindowFact { is_hidden_from_capture: true, ..window("Vault") });
        if (300..312).contains(&second) {
            snapshot.cpu_by_app.insert("Vault".into(), 5.0);
        }
        snapshot
    });
    assert_eq!(apps["Vault"].finding, None);
}

#[test]
fn an_app_with_nothing_that_bears_on_ai_is_forgotten_once_quiet() {
    let mut bench = Bench::default();
    bench.run(5, |_| SecondSnapshot {
        windows: vec![window("Notes")],
        ..SecondSnapshot::quiet_with_the_network_in_view()
    });
    let later = bench.run(300, |_| SecondSnapshot::quiet_with_the_network_in_view());
    assert!(!later.contains_key("Notes"));
}

#[test]
fn an_app_with_a_listed_name_keeps_its_finding_after_going_quiet() {
    let mut bench = Bench::default();
    bench.run(3, |_| SecondSnapshot {
        windows: vec![window("Cluely")],
        ..SecondSnapshot::quiet_with_the_network_in_view()
    });
    let later = bench.run(300, |_| SecondSnapshot::quiet_with_the_network_in_view());
    assert_eq!(level(&later, "Cluely"), Some(AiFindingLevel::AiUse));
}

#[test]
fn no_ai_finding_is_given_for_any_app_until_every_origin_asked_for_is_known() {
    let mut judge = EvidenceJudge::new();
    let snapshot = SecondSnapshot {
        windows: vec![window("Browser")],
        connections: [connection("agent", "api.anthropic.com"), connection("Browser", "chatgpt.com")].into(),
        ..SecondSnapshot::quiet_with_the_network_in_view()
    };
    let first = judge.observe(&snapshot, &Environment::with_nothing_out_of_view());
    assert_eq!(first.origins_wanted, ["Browser", "agent"]);
    assert!(first.apps.iter().all(|app| app.finding.is_none()));

    let partly = judge.learn([("Browser".to_string(), installed())]);
    assert_eq!(partly.origins_wanted, ["agent"]);
    assert!(partly.apps.iter().all(|app| app.finding.is_none()), "one app's origin can change how another is judged");

    let settled = judge.learn([("agent".to_string(), started_by("Terminal"))]);
    assert_eq!(settled.origins_wanted, Vec::<String>::new());
    assert_eq!(settled.apps.iter().filter(|app| app.finding.is_some()).count(), 2);
}

#[test]
fn every_app_followed_is_asked_about_once_and_again_when_it_first_bears_on_ai() {
    let mut judge = EvidenceJudge::new();
    let quiet_work = SecondSnapshot {
        windows: vec![window("Editor"), window("Notes")],
        ..SecondSnapshot::quiet_with_the_network_in_view()
    };
    let first = judge.observe(&quiet_work, &Environment::with_nothing_out_of_view());
    assert_eq!(first.origins_wanted, ["Editor", "Notes"]);

    let settled = judge.learn([
        ("Editor".to_string(), installed()),
        ("Notes".to_string(), installed()),
        ("Nowhere".to_string(), unsigned()),
    ]);
    assert_eq!(settled.origins_wanted, Vec::<String>::new());
    let names: Vec<&str> = settled.apps.iter().map(|app| app.name.as_str()).collect();
    assert_eq!(names, ["Editor", "Notes"], "an answer about an app the rules do not follow is ignored");
    assert_eq!(
        judge.observe(&quiet_work, &Environment::with_nothing_out_of_view()).origins_wanted,
        Vec::<String>::new()
    );

    let chatting = SecondSnapshot { connections: [connection("Notes", "chatgpt.com")].into(), ..quiet_work };
    assert_eq!(
        judge.observe(&chatting, &Environment::with_nothing_out_of_view()).origins_wanted,
        ["Notes"],
        "a finding rests on an origin read once the app bears on it"
    );
}

#[test]
fn an_origin_that_could_not_be_read_is_never_reported_as_unsigned() {
    let mut judge = EvidenceJudge::new();
    let snapshot = SecondSnapshot {
        windows: vec![hidden_overlay("Helper")],
        connections: [connection("Helper", "api.openai.com")].into(),
        ..SecondSnapshot::quiet_with_the_network_in_view()
    };
    let mut report = EvidenceThisSecond::default();
    for _ in 0..15 {
        judge.observe(&snapshot, &Environment::with_nothing_out_of_view());
        report = judge.learn([("Helper".to_string(), Origin::default())]);
    }
    let evidence = &report.apps[0].finding.as_ref().unwrap().evidence;
    assert!(!evidence.iter().any(|line| line.seen.contains("igned")), "{evidence:?}");
}

#[test]
fn the_report_lists_what_is_out_of_view() {
    let mut judge = EvidenceJudge::new();
    let unseen = SecondSnapshot { is_network_visible: false, ..SecondSnapshot::quiet_with_the_network_in_view() };
    let environment = Environment { display_count: 2, ..Environment::with_nothing_out_of_view() };
    let whats: Vec<String> =
        judge.observe(&unseen, &environment).not_covered.into_iter().map(|spot| spot.what).collect();
    assert_eq!(whats, ["Network connections", "A second display"]);
    assert_eq!(
        judge
            .observe(&SecondSnapshot::quiet_with_the_network_in_view(), &Environment::with_nothing_out_of_view())
            .not_covered,
        []
    );
}

#[test]
fn the_evidence_of_an_app_survives_a_round_trip_as_json_under_its_wire_names() {
    let apps = Bench::default().run(15, |_| SecondSnapshot {
        windows: vec![hidden_overlay("Helper")],
        connections: [connection("Helper", "api.openai.com")].into(),
        ..SecondSnapshot::quiet_with_the_network_in_view()
    });
    let json = serde_json::to_string(&apps["Helper"]).unwrap();
    let written: serde_json::Value = serde_json::from_str(&json).unwrap();
    let names = |object: &serde_json::Value| object.as_object().unwrap().keys().cloned().collect::<Vec<String>>();
    assert_eq!(
        names(&written),
        ["finding", "flags", "isUserFacing", "name", "reason", "secondsByUsage", "surfaces", "usage", "usageLabel"]
    );
    assert_eq!(names(&written["surfaces"][0]), ["detail", "isActive", "name"]);
    assert_eq!(names(&written["secondsByUsage"][0]), ["label", "seconds", "usage"]);
    assert_eq!(written["finding"]["level"], "hiddenAssistant");
    let back: AppEvidence = serde_json::from_str(&json).unwrap();
    assert_eq!(back, apps["Helper"]);
}
