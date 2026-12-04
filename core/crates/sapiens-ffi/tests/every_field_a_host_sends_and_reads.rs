// SPDX-License-Identifier: AGPL-3.0-only
#![allow(clippy::unwrap_used, clippy::expect_used, reason = "a test that cannot go on fails there and then")]
use std::collections::BTreeMap;

use adapter_replay::invitation_links::link_that_opens_the_app;
use sapiens_domain::{
    AiFinding, AiFindingLevel, AppEvidence, BlindSpot, Camera, CameraAndMicrophoneLevel, ConcludeRefusal,
    ConnectionBurst, DeclaredDeviceKind, DeviceProvider, EndedBy, Environment, EvidenceLine, EvidenceThisSecond, Icon,
    InputCounts, Invitation, ObservationLevel, Origin, Policy, SecondSnapshot, SessionClosing, SessionOpening,
    SessionReport, Signature, SoftwareDevices, SoundInput, Surface, Usage, UsageSeconds, WindowFact,
};
use sapiens_ffi::c_interface::{begin_json, invitation_from_link_json};
use sapiens_ffi::documents::LinkRefusalReason;
use sapiens_ports::driving::EvidenceSession;

const EVERY_FIELD: &str = include_str!("../../../fixtures/formats/every-field-a-host-sends-and-reads.json");
const INVITATION_AS_SPECIFIED: &str = include_str!("../../../fixtures/formats/invitation.json");
const PNG_OF_ONE_PIXEL: &str =
    "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP4z8DwHwAFAAH/q842iQAAAABJRU5ErkJggg==";

fn provider() -> DeviceProvider {
    DeviceProvider {
        identifier: "com.example.driver".into(),
        maker: Some("Example Audio".into()),
        is_part_of_the_operating_system: true,
    }
}

fn snapshot_with_every_field_stated() -> SecondSnapshot {
    SecondSnapshot {
        cpu_by_app: BTreeMap::from([("Editor".to_string(), 12.5)]),
        windows: vec![WindowFact {
            app: "Editor".into(),
            width: 1280.0,
            height: 720.0,
            alpha: 0.5,
            is_normal_level: false,
            is_hidden_from_capture: true,
        }],
        apps_of_off_screen_windows_hidden_from_capture: vec!["Helper".into()],
        focused_app: Some("Editor".into()),
        seconds_since_the_last_input: 3,
        input: InputCounts { keys: 4, clicks: 2, scrolls: 1 },
        playing_apps: vec!["Meeting".into()],
        microphone_apps: vec!["Meeting".into()],
        sound_inputs: vec![SoundInput {
            app: "Meeting".into(),
            declared_kind: DeclaredDeviceKind::Software,
            provider: Some(provider()),
            is_also_a_sound_output_of_the_app: true,
        }],
        cameras: vec![Camera {
            declared_kind: DeclaredDeviceKind::BuiltIn,
            provider: Some(provider()),
            is_in_use: Some(true),
        }],
        connections: BTreeMap::from([(
            "Editor".to_string(),
            ConnectionBurst { count: 2, destinations: vec!["api.example.com".into()] },
        )]),
        connections_of_programs_that_could_not_be_named: 1,
        seconds_not_observed_before_this_one: 2,
        is_network_visible: true,
    }
}

fn environment_with_every_field_stated() -> Environment {
    Environment {
        can_read_keyboard_focus: true,
        can_count_input: true,
        can_read_whether_windows_hide_from_capture: true,
        can_read_sound_inputs: true,
        can_read_cameras: true,
        display_count: 2,
        is_mirrored: true,
        is_virtual_machine: true,
    }
}

fn origin_with_every_field_stated() -> Origin {
    Origin {
        location: "/Applications/Editor.app".into(),
        signature: Signature::Developer,
        is_in_unusual_place: true,
        launcher: Some("Terminal".into()),
        has_name_twin: true,
        is_part_of_the_operating_system: true,
        icon: Some(Icon::try_from(PNG_OF_ONE_PIXEL.to_string()).unwrap()),
    }
}

fn evidence_with_every_field_stated() -> EvidenceThisSecond {
    EvidenceThisSecond {
        apps: vec![AppEvidence {
            name: "Editor".into(),
            usage: Usage::ActiveUse,
            usage_label: Usage::ActiveUse.label().into(),
            reason: "Has keyboard focus".into(),
            flags: vec!["Hidden from screen capture".into()],
            finding: Some(AiFinding {
                level: AiFindingLevel::Suspected,
                label: AiFindingLevel::Suspected.label().into(),
                evidence: vec![EvidenceLine {
                    seen: "Had windows that screen capture cannot see".into(),
                    measure: Some("12s".into()),
                    services: Vec::new(),
                }],
            }),
            surfaces: vec![Surface { name: "Window".into(), is_active: true, detail: "1280 by 720".into() }],
            seconds_by_usage: vec![UsageSeconds {
                usage: Usage::ActiveUse,
                label: Usage::ActiveUse.label().into(),
                seconds: 12,
            }],
            is_user_facing: true,
        }],
        not_covered: vec![BlindSpot {
            what: "A second display".into(),
            detail: "Connected. What it shows cannot be known.".into(),
        }],
        origins_wanted: vec!["Editor".into()],
    }
}

struct SessionThatOnlyBegins;

impl EvidenceSession for SessionThatOnlyBegins {
    fn begin(&mut self, _opening: SessionOpening) {}

    fn restart_rules(&mut self) {}

    fn observe(&mut self, _snapshot: &SecondSnapshot, _environment: &Environment) -> EvidenceThisSecond {
        EvidenceThisSecond::default()
    }

    fn learn(&mut self, _origins: Vec<(String, Origin)>) -> EvidenceThisSecond {
        EvidenceThisSecond::default()
    }

    fn conclude(&mut self, _closing: SessionClosing) -> Result<SessionReport, ConcludeRefusal> {
        Err(ConcludeRefusal::NotBegun)
    }
}

fn invitation() -> Invitation {
    let mut as_specified: serde_json::Value = serde_json::from_str(INVITATION_AS_SPECIFIED).unwrap();
    as_specified["logo"] = serde_json::json!(PNG_OF_ONE_PIXEL);
    serde_json::from_value(as_specified).unwrap()
}

fn begin_reply_with_every_field_stated() -> serde_json::Value {
    let request =
        serde_json::json!({"invitation": invitation(), "startedAt": "2026-12-04T10:02:11Z", "isRehearsal": false});
    serde_json::from_str(&begin_json(&mut SessionThatOnlyBegins, &request.to_string())).unwrap()
}

fn invitation_from_link_reply_with_every_field_stated() -> serde_json::Value {
    let request = serde_json::json!({"link": link_that_opens_the_app(&invitation()).unwrap()});
    serde_json::from_str(&invitation_from_link_json(&request.to_string())).unwrap()
}

fn every<Value: Copy>(first: Value, after: fn(Value) -> Option<Value>) -> Vec<Value> {
    std::iter::successors(Some(first), |value| after(*value)).collect()
}

fn every_value_of_each_enum_a_host_mirrors() -> serde_json::Value {
    serde_json::json!({
        "AiFindingLevel": every(AiFindingLevel::HiddenAssistant, |level| match level {
            AiFindingLevel::HiddenAssistant => Some(AiFindingLevel::Suspected),
            AiFindingLevel::Suspected => Some(AiFindingLevel::AiUse),
            AiFindingLevel::AiUse => None,
        }),
        "CameraAndMicrophoneLevel": every(CameraAndMicrophoneLevel::AlteredCameraOrVoice, |level| match level {
            CameraAndMicrophoneLevel::AlteredCameraOrVoice => Some(CameraAndMicrophoneLevel::Suspected),
            CameraAndMicrophoneLevel::Suspected => Some(CameraAndMicrophoneLevel::SoftwareDeviceUse),
            CameraAndMicrophoneLevel::SoftwareDeviceUse => None,
        }),
        "DeclaredDeviceKind": every(DeclaredDeviceKind::BuiltIn, |kind| match kind {
            DeclaredDeviceKind::BuiltIn => Some(DeclaredDeviceKind::External),
            DeclaredDeviceKind::External => Some(DeclaredDeviceKind::Phone),
            DeclaredDeviceKind::Phone => Some(DeclaredDeviceKind::Software),
            DeclaredDeviceKind::Software => Some(DeclaredDeviceKind::Combined),
            DeclaredDeviceKind::Combined => Some(DeclaredDeviceKind::Unknown),
            DeclaredDeviceKind::Unknown => None,
        }),
        "EndedBy": every(EndedBy::Schedule, |ended_by| match ended_by {
            EndedBy::Schedule => Some(EndedBy::Candidate),
            EndedBy::Candidate => None,
        }),
        "LinkRefusalReason": every(LinkRefusalReason::Missing, |reason| match reason {
            LinkRefusalReason::Missing => Some(LinkRefusalReason::Unreadable),
            LinkRefusalReason::Unreadable => Some(LinkRefusalReason::UnknownVersion),
            LinkRefusalReason::UnknownVersion => Some(LinkRefusalReason::Invalid),
            LinkRefusalReason::Invalid => None,
        }),
        "ObservationLevel": every(ObservationLevel::Standard, |level| match level {
            ObservationLevel::Standard => Some(ObservationLevel::Full),
            ObservationLevel::Full => None,
        }),
        "Policy": every(Policy::NotAllowed, |policy| match policy {
            Policy::NotAllowed => Some(Policy::AllowedIfDisclosed),
            Policy::AllowedIfDisclosed => Some(Policy::Allowed),
            Policy::Allowed => None,
        }),
        "Signature": every(Signature::Unknown, |signature| match signature {
            Signature::Unknown => Some(Signature::Unsigned),
            Signature::Unsigned => Some(Signature::SelfSigned),
            Signature::SelfSigned => Some(Signature::Developer),
            Signature::Developer => None,
        }),
        "SoftwareDevices": every(SoftwareDevices::Camera, |devices| match devices {
            SoftwareDevices::Camera => Some(SoftwareDevices::Microphone),
            SoftwareDevices::Microphone => Some(SoftwareDevices::CameraAndMicrophone),
            SoftwareDevices::CameraAndMicrophone => None,
        }),
        "Usage": every(Usage::ActiveUse, |usage| match usage {
            Usage::ActiveUse => Some(Usage::PassiveUse),
            Usage::PassiveUse => Some(Usage::Background),
            Usage::Background => Some(Usage::Idle),
            Usage::Idle => None,
        }),
    })
}

fn written_today() -> serde_json::Value {
    serde_json::json!({
        "observe": {
            "snapshot": snapshot_with_every_field_stated(),
            "environment": environment_with_every_field_stated(),
        },
        "learn": {"origins": {"Editor": origin_with_every_field_stated()}},
        "evidenceThisSecond": evidence_with_every_field_stated(),
        "beginReply": begin_reply_with_every_field_stated(),
        "invitationFromLinkReply": invitation_from_link_reply_with_every_field_stated(),
        "everyValueOfEachEnum": every_value_of_each_enum_a_host_mirrors(),
    })
}

#[test]
fn the_fixture_the_hosts_hold_their_types_to_states_every_field_the_core_reads_and_writes_today() {
    let fixture: serde_json::Value = serde_json::from_str(EVERY_FIELD).unwrap();
    let today = written_today();
    assert_eq!(
        fixture,
        today,
        "the fixture is stale; with every field stated the core writes today\n{}",
        serde_json::to_string_pretty(&today).unwrap()
    );
}

#[test]
fn the_core_reads_back_from_the_fixture_every_field_a_host_sends() {
    let fixture: serde_json::Value = serde_json::from_str(EVERY_FIELD).unwrap();
    let snapshot: SecondSnapshot = serde_json::from_value(fixture["observe"]["snapshot"].clone()).unwrap();
    let environment: Environment = serde_json::from_value(fixture["observe"]["environment"].clone()).unwrap();
    let origin: Origin = serde_json::from_value(fixture["learn"]["origins"]["Editor"].clone()).unwrap();
    assert_eq!(snapshot, snapshot_with_every_field_stated());
    assert_eq!(environment, environment_with_every_field_stated());
    assert_eq!(origin, origin_with_every_field_stated());
}
