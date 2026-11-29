// SPDX-License-Identifier: AGPL-3.0-only
use std::cell::Cell;

use sapiens_domain::{EndedBy, Invitation};
use sapiens_windows::session::{run, Clock};
use sapiens_windows::{consent, report_file, report_mail, report_wording, sealed_report};

const INVITATION: &str = include_str!("../../../core/fixtures/formats/invitation.json");
const WORDING: &str = include_str!("../../../core/fixtures/wording/invitation.json");
const WORDING_OF_SENDING_THE_REPORT: &str = include_str!("../../../core/fixtures/wording/report-sending.json");
const TEN_O_CLOCK_ON_THE_DAY: u64 = 1_796_378_400;

struct ClockThatJumpsASecondEachWait {
    now: u64,
}

impl Clock for ClockThatJumpsASecondEachWait {
    fn seconds_since_1970(&self) -> u64 {
        self.now
    }

    fn wait_a_second(&mut self) {
        self.now += 1;
    }
}

fn invitation_of(minutes: u32) -> Invitation {
    let mut fields: serde_json::Value = serde_json::from_str(INVITATION).unwrap();
    fields["minutes"] = serde_json::json!(minutes);
    serde_json::from_value(fields).unwrap()
}

fn invitation_titled(title: &str) -> Invitation {
    let mut fields: serde_json::Value = serde_json::from_str(INVITATION).unwrap();
    fields["title"] = serde_json::json!(title);
    serde_json::from_value(fields).unwrap()
}

fn report_of(concluded: &sapiens_windows::session::ConcludedSession) -> serde_json::Value {
    serde_json::from_slice(&concluded.report_as_the_core_wrote_it).unwrap()
}

#[cfg(not(windows))]
#[test]
fn a_session_runs_for_the_minutes_of_its_invitation_and_its_report_says_what_was_not_covered() {
    let invitation = invitation_of(5);
    let mut clock = ClockThatJumpsASecondEachWait { now: TEN_O_CLOCK_ON_THE_DAY };
    let mut times_shown = 0;
    let mut shown: Vec<sapiens_domain::BlindSpot> = Vec::new();
    let concluded = run(&mut sapiens_windows::poller(), &invitation, &mut clock, &|| false, &mut |not_covered| {
        times_shown += 1;
        shown = not_covered.to_vec();
    })
    .unwrap();

    assert_eq!(concluded.ended_by, EndedBy::Schedule);
    assert_eq!(concluded.started_at, "2026-12-04T10:00:00Z");
    assert_eq!(clock.now, sapiens_windows::session::ends_at(&invitation, TEN_O_CLOCK_ON_THE_DAY));
    assert_eq!(times_shown, 1, "what is not covered is shown again only when it changes");
    assert!(shown.iter().any(|spot| spot.what == "Network connections"));

    let report = report_of(&concluded);
    assert_eq!(report["session"]["startedAt"], "2026-12-04T10:00:00Z");
    assert_eq!(report["session"]["endedAt"], "2026-12-04T10:05:00Z");
    assert_eq!(report["session"]["endedBy"], "schedule");
    assert_eq!(report["session"]["isRehearsal"], false);
    assert_eq!(report["session"]["secondsCovered"], 300);
    assert_eq!(report["invitation"], serde_json::to_value(&invitation).unwrap());
    assert_eq!(report["writtenBy"]["build"], "windows");
    assert!(report["notCovered"].as_array().unwrap().iter().any(|spot| spot["what"] == "Network connections"));
    assert_eq!(report["version"], 3);
    assert_eq!(report["cameraAndMicrophone"]["finding"], serde_json::Value::Null);
}

#[cfg(not(windows))]
#[test]
fn what_the_candidate_is_shown_while_the_session_runs_holds_no_word_of_the_camera_and_microphone_level() {
    let invitation = invitation_of(5);
    let mut clock = ClockThatJumpsASecondEachWait { now: TEN_O_CLOCK_ON_THE_DAY };
    let mut shown: Vec<String> = Vec::new();
    run(&mut sapiens_windows::poller(), &invitation, &mut clock, &|| false, &mut |not_covered| {
        shown.extend(not_covered.iter().flat_map(|spot| [spot.what.clone(), spot.detail.clone()]));
    })
    .unwrap();

    let shown = shown.join(" ").to_lowercase();
    for level in [
        sapiens_domain::CameraAndMicrophoneLevel::SoftwareDeviceUse,
        sapiens_domain::CameraAndMicrophoneLevel::Suspected,
        sapiens_domain::CameraAndMicrophoneLevel::AlteredCameraOrVoice,
    ] {
        assert!(!shown.contains(&level.label().to_lowercase()), "{} in: {shown}", level.label());
    }
}

#[cfg(not(windows))]
#[test]
fn the_report_the_host_seals_is_byte_for_byte_what_the_c_interface_answers_for_the_same_session() {
    const SECONDS_OBSERVED: u64 = 7;
    let invitation = invitation_of(45);
    let mut clock = ClockThatJumpsASecondEachWait { now: TEN_O_CLOCK_ON_THE_DAY };
    let seconds_asked_about = Cell::new(0);
    let ended_after_the_seconds_observed = || {
        seconds_asked_about.set(seconds_asked_about.get() + 1);
        seconds_asked_about.get() >= SECONDS_OBSERVED
    };
    let concluded =
        run(&mut sapiens_windows::poller(), &invitation, &mut clock, &ended_after_the_seconds_observed, &mut |_| {})
            .unwrap();

    let mut session = sapiens_application::JudgeSession::new();
    let opening =
        serde_json::json!({"invitation": invitation, "startedAt": "2026-12-04T10:00:00Z", "isRehearsal": false});
    sapiens_ffi::begin_json(&mut session, &opening.to_string());
    let a_second_with_nothing_in_view = serde_json::json!({
        "snapshot": {"isNetworkVisible": false},
        "environment": {"canReadKeyboardFocus": false, "canReadWhetherWindowsHideFromCapture": false,
                        "canReadSoundInputs": false, "canReadCameras": false, "displayCount": 1, "isMirrored": false, "isVirtualMachine": false},
    });
    for _ in 0..SECONDS_OBSERVED {
        sapiens_ffi::observe_json(&mut session, &a_second_with_nothing_in_view.to_string());
    }
    let closing = serde_json::json!({
        "endedAt": "2026-12-04T10:00:07Z",
        "endedBy": "candidate",
        "writtenBy": {"version": env!("CARGO_PKG_VERSION"), "build": "windows"},
    });
    let answered = sapiens_ffi::conclude_json(&mut session, &closing.to_string());

    assert!(answered.contains(r#""secondsCovered":7"#), "{answered}");
    assert_eq!(String::from_utf8(concluded.report_as_the_core_wrote_it).unwrap(), answered);
}

#[test]
fn a_session_the_candidate_ends_says_so_and_its_report_is_sealed_under_its_invitation() {
    let invitation = invitation_of(45);
    let mut clock = ClockThatJumpsASecondEachWait { now: TEN_O_CLOCK_ON_THE_DAY };
    let seconds_asked_about = Cell::new(0);
    let ended_after_twenty_seconds = || {
        seconds_asked_about.set(seconds_asked_about.get() + 1);
        seconds_asked_about.get() >= 20
    };
    let concluded =
        run(&mut sapiens_windows::poller(), &invitation, &mut clock, &ended_after_twenty_seconds, &mut |_| {}).unwrap();

    assert_eq!(concluded.ended_by, EndedBy::Candidate);
    assert_eq!(report_of(&concluded)["session"]["endedBy"], "candidate");
    assert_eq!(report_of(&concluded)["session"]["endedAt"], "2026-12-04T10:00:20Z");
    let sealed = sealed_report::seal(&concluded.report_as_the_core_wrote_it, &invitation).unwrap();
    assert_eq!(&sealed[..sealed_report::MARKER_OF_A_SEALED_REPORT.len()], sealed_report::MARKER_OF_A_SEALED_REPORT);
    assert_eq!(
        report_file::name(invitation.title(), &concluded.started_at),
        "Senior engineer interview 2026-12-04.sapiens"
    );
}

#[test]
fn what_the_candidate_agrees_to_is_said_in_the_words_the_site_and_the_mac_app_use() {
    let words: serde_json::Value = serde_json::from_str(WORDING).unwrap();
    let invitation = invitation_of(45);
    let listed = |level: sapiens_domain::ObservationLevel| serde_json::json!(consent::what_is_observed(level));
    assert_eq!(listed(sapiens_domain::ObservationLevel::Standard), words["whatIsObserved"]["standard"]);
    assert_eq!(listed(sapiens_domain::ObservationLevel::Full), words["whatIsObserved"]["full"]);
    assert_eq!(serde_json::json!(consent::WHAT_IS_NEVER_READ), words["whatIsNeverRead"]);
    assert_eq!(consent::how_the_report_travels(&invitation), words["howTheReportTravels"].as_str().unwrap());
    for (policy, in_words) in words["policyInWords"].as_object().unwrap() {
        let policy: sapiens_domain::Policy = serde_json::from_value(serde_json::json!(policy)).unwrap();
        assert_eq!(consent::policy_in_words(policy), in_words.as_str().unwrap());
    }
    let agreed_to = consent::what_the_candidate_agrees_to(&invitation);
    assert!(agreed_to.starts_with("Dana Okafor at Northwind is asking you to run Sapiens."));
    assert!(agreed_to.contains(consent::CONNECTIONS_ARE_NOT_OBSERVED_ON_WINDOWS));
    assert!(agreed_to.contains(consent::CAMERAS_AND_SOUND_INPUTS_ARE_NOT_READ_ON_WINDOWS));
    assert!(agreed_to.contains("Northwind's policy for this interview: AI tools are not allowed."));
}

#[test]
fn what_the_candidate_is_told_about_the_ended_session_and_its_report_is_what_the_mac_app_says() {
    let words: serde_json::Value = serde_json::from_str(WORDING_OF_SENDING_THE_REPORT).unwrap();
    let invitation = invitation_of(45);
    assert_eq!(words["forTheInvitationIn"], "core/fixtures/formats/invitation.json");
    assert_eq!(report_wording::how_it_ended(EndedBy::Schedule), words["howItEnded"]["schedule"]);
    assert_eq!(report_wording::how_it_ended(EndedBy::Candidate), words["howItEnded"]["candidate"]);
    assert_eq!(report_wording::who_can_open_it(&invitation), words["whoCanOpenIt"].as_str().unwrap());
    assert_eq!(report_wording::how_to_send_it_by_hand(&invitation), words["howToSendItByHand"].as_str().unwrap());
    assert_eq!(
        report_file::name(invitation.title(), words["startedAt"].as_str().unwrap()),
        words["savedAs"].as_str().unwrap()
    );
    let with_what_a_file_name_cannot_hold = &words["aTitleWithWhatAFileNameCannotHold"];
    assert_eq!(
        report_file::name(
            with_what_a_file_name_cannot_hold["title"].as_str().unwrap(),
            words["startedAt"].as_str().unwrap()
        ),
        with_what_a_file_name_cannot_hold["savedAs"].as_str().unwrap()
    );
}

#[test]
fn the_mail_that_carries_the_report_is_worded_as_the_mac_app_words_it() {
    let words: serde_json::Value = serde_json::from_str(WORDING_OF_SENDING_THE_REPORT).unwrap();
    let invitation = invitation_of(45);
    let saved_as = words["savedAs"].as_str().unwrap();
    assert_eq!(report_mail::subject(&invitation), words["mail"]["subject"].as_str().unwrap());
    assert_eq!(
        report_mail::body(&invitation, saved_as, words["reportPage"].as_str()),
        words["mail"]["body"].as_str().unwrap()
    );
    assert_eq!(
        report_mail::body(&invitation, saved_as, None),
        words["mail"]["bodyOfAHostBuiltWithoutTheAddressOfThePage"].as_str().unwrap()
    );
    let on_one_line = &words["aTitleIsPutOnOneLine"];
    assert_eq!(
        report_mail::subject(&invitation_titled(on_one_line["title"].as_str().unwrap())),
        on_one_line["subject"].as_str().unwrap()
    );
}

#[test]
fn the_mail_draft_is_addressed_to_the_interviewer_and_parts_its_paragraphs_as_mail_does() {
    let invitation = invitation_of(45);
    let link = report_mail::draft_link(&invitation, "Interview 2026-12-04.sapiens", None);
    assert!(link.starts_with(
        "mailto:dana.okafor@northwind.example?subject=Sapiens%20report%3A%20Senior%20engineer%20interview&body="
    ));
    assert!(link.contains("%0D%0A%0D%0A"), "paragraphs are parted by the line endings of mail");
    assert!(!link.contains(' ') && !link.contains('\n'));
}
