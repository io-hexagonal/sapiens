// SPDX-License-Identifier: AGPL-3.0-only
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::blind_spot::BlindSpot;
use crate::camera_and_microphone::{CameraAndMicrophone, CameraAndMicrophoneFields};
use crate::evidence::{AiFinding, AiFindingLevel, Usage, UsageSeconds};
use crate::evidence_line::EvidenceLine;
use crate::focus_stretch::FocusStretch;
use crate::icon::Icon;
use crate::invitation::Invitation;
use crate::policy::Policy;
use crate::report_version::ReportVersion;
use crate::report_writer::ReportWriter;
use crate::required_nullable::required_nullable;
use crate::session_closing::{EndedBy, SessionClosing};
use crate::session_evidence::{AppOverTheSession, DevicesOverTheSession, SessionEvidence};
use crate::session_opening::{InvitationMissing, SessionOpening};
use crate::utc_timestamp::UtcTimestamp;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "SessionReportFields", into = "SessionReportFields")]
pub struct SessionReport {
    pub version: ReportVersion,
    pub invitation: Option<Invitation>,
    pub session: SessionSummary,
    pub written_by: ReportWriter,
    pub not_covered: Vec<BlindSpot>,
    pub apps: Vec<AppReport>,
    pub camera_and_microphone: Option<CameraAndMicrophone>,
    pub parts_of_the_operating_system_left_out: u32,
    pub timeline: Vec<FocusStretch>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SessionReportFields {
    version: ReportVersion,
    #[serde(deserialize_with = "required_nullable")]
    invitation: Option<Invitation>,
    session: SessionSummary,
    written_by: ReportWriter,
    not_covered: Vec<BlindSpot>,
    apps: Vec<AppReport>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    camera_and_microphone: Option<CameraAndMicrophoneFields>,
    parts_of_the_operating_system_left_out: u32,
    timeline: Vec<FocusStretch>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InvalidSessionReport {
    InvitationMissing(InvitationMissing),
    PlacedDifferentlyByThePolicyTable { app: String, is_within_policy: bool },
    IconWithoutAFinding { app: String },
    FindingInARehearsal { app: String },
    CameraAndMicrophoneInTheFirstVersion,
    CameraAndMicrophoneMissing,
    CameraAndMicrophoneFindingInTheSecondVersion,
    CameraAndMicrophoneFindingMissing,
    CameraAndMicrophoneInARehearsal,
}

impl fmt::Display for InvalidSessionReport {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InvalidSessionReport::InvitationMissing(missing) => missing.fmt(formatter),
            InvalidSessionReport::PlacedDifferentlyByThePolicyTable { app, is_within_policy } => write!(
                formatter,
                "the finding of {app} must have isWithinPolicy {is_within_policy}, by the policy table"
            ),
            InvalidSessionReport::IconWithoutAFinding { app } => {
                write!(formatter, "{app} must have no icon, because only an app with a finding carries one")
            }
            InvalidSessionReport::FindingInARehearsal { app } => {
                write!(formatter, "{app} must have no finding, because the report of a rehearsal carries none")
            }
            InvalidSessionReport::CameraAndMicrophoneInTheFirstVersion => write!(
                formatter,
                "cameraAndMicrophone is not a field version {} knows",
                u32::from(ReportVersion::First)
            ),
            InvalidSessionReport::CameraAndMicrophoneMissing => write!(
                formatter,
                "cameraAndMicrophone is missing, and versions {} and {} always state it",
                u32::from(ReportVersion::WithCameraAndMicrophone),
                u32::from(ReportVersion::WithCameraAndMicrophoneFinding)
            ),
            InvalidSessionReport::CameraAndMicrophoneFindingInTheSecondVersion => write!(
                formatter,
                "cameraAndMicrophone.finding is not a field version {} knows",
                u32::from(ReportVersion::WithCameraAndMicrophone)
            ),
            InvalidSessionReport::CameraAndMicrophoneFindingMissing => write!(
                formatter,
                "cameraAndMicrophone.finding is missing, and version {} always states it",
                u32::from(ReportVersion::WithCameraAndMicrophoneFinding)
            ),
            InvalidSessionReport::CameraAndMicrophoneInARehearsal => write!(
                formatter,
                "cameraAndMicrophone must state nothing, because the report of a rehearsal carries no camera line, \
                 no sound input, no program by name and no finding"
            ),
        }
    }
}

impl TryFrom<SessionReportFields> for SessionReport {
    type Error = InvalidSessionReport;

    fn try_from(fields: SessionReportFields) -> Result<Self, Self::Error> {
        if fields.invitation.is_none() && !fields.session.is_rehearsal {
            return Err(InvalidSessionReport::InvitationMissing(InvitationMissing));
        }
        let states_its_finding =
            fields.camera_and_microphone.as_ref().map(CameraAndMicrophoneFields::states_its_finding);
        let carries_the_part = fields.version.carries_the_camera_and_microphone_part();
        let carries_its_finding = fields.version.carries_the_camera_and_microphone_finding();
        match states_its_finding {
            Some(_) if !carries_the_part => return Err(InvalidSessionReport::CameraAndMicrophoneInTheFirstVersion),
            None if carries_the_part => return Err(InvalidSessionReport::CameraAndMicrophoneMissing),
            Some(true) if !carries_its_finding => {
                return Err(InvalidSessionReport::CameraAndMicrophoneFindingInTheSecondVersion)
            }
            Some(false) if carries_its_finding => return Err(InvalidSessionReport::CameraAndMicrophoneFindingMissing),
            None | Some(_) => {}
        }
        let camera_and_microphone = fields.camera_and_microphone.map(CameraAndMicrophone::from);
        let policy = fields.invitation.as_ref().map(Invitation::policy);
        for app in &fields.apps {
            if app.icon.is_some() && app.finding.is_none() {
                return Err(InvalidSessionReport::IconWithoutAFinding { app: app.name.clone() });
            }
            if fields.session.is_rehearsal && app.finding.is_some() {
                return Err(InvalidSessionReport::FindingInARehearsal { app: app.name.clone() });
            }
            if let Some(finding) = &app.finding {
                let is_within_policy = is_within(policy, finding.level);
                if finding.is_within_policy != is_within_policy {
                    return Err(InvalidSessionReport::PlacedDifferentlyByThePolicyTable {
                        app: app.name.clone(),
                        is_within_policy,
                    });
                }
            }
        }
        let states_something = camera_and_microphone.as_ref().is_some_and(|stated| !stated.states_nothing());
        if fields.session.is_rehearsal && states_something {
            return Err(InvalidSessionReport::CameraAndMicrophoneInARehearsal);
        }
        Ok(SessionReport {
            version: fields.version,
            invitation: fields.invitation,
            session: fields.session,
            written_by: fields.written_by,
            not_covered: fields.not_covered,
            apps: fields.apps,
            camera_and_microphone,
            parts_of_the_operating_system_left_out: fields.parts_of_the_operating_system_left_out,
            timeline: fields.timeline,
        })
    }
}

impl From<SessionReport> for SessionReportFields {
    fn from(report: SessionReport) -> Self {
        SessionReportFields {
            version: report.version,
            invitation: report.invitation,
            session: report.session,
            written_by: report.written_by,
            not_covered: report.not_covered,
            apps: report.apps,
            camera_and_microphone: report
                .camera_and_microphone
                .map(|part| CameraAndMicrophoneFields::written(part, report.version)),
            parts_of_the_operating_system_left_out: report.parts_of_the_operating_system_left_out,
            timeline: report.timeline,
        }
    }
}

impl SessionReport {
    pub fn of(opening: &SessionOpening, closing: SessionClosing, evidence: SessionEvidence) -> Self {
        let policy = opening.invitation().map(Invitation::policy);
        let app_report = |app| {
            if opening.is_rehearsal() {
                AppReport::without_what_was_found(app)
            } else {
                AppReport::of(app, policy)
            }
        };
        let devices = if opening.is_rehearsal() { DevicesOverTheSession::default() } else { evidence.devices };
        SessionReport {
            version: ReportVersion::WithCameraAndMicrophoneFinding,
            invitation: opening.invitation().cloned(),
            session: SessionSummary {
                started_at: opening.started_at().clone(),
                ended_at: closing.ended_at,
                ended_by: closing.ended_by,
                is_rehearsal: opening.is_rehearsal(),
                seconds_covered: evidence.seconds_covered,
            },
            written_by: closing.written_by,
            not_covered: evidence.not_covered.into_iter().chain(devices.not_covered).collect(),
            apps: evidence.apps.into_iter().map(app_report).collect(),
            camera_and_microphone: Some(devices.camera_and_microphone),
            parts_of_the_operating_system_left_out: evidence.parts_of_the_operating_system_left_out,
            timeline: evidence.timeline,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SessionSummary {
    pub started_at: UtcTimestamp,
    pub ended_at: UtcTimestamp,
    pub ended_by: EndedBy,
    pub is_rehearsal: bool,
    pub seconds_covered: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AppReport {
    pub name: String,
    #[serde(deserialize_with = "required_nullable")]
    pub icon: Option<Icon>,
    pub usage_at_the_end: Usage,
    pub usage_at_the_end_label: String,
    pub seconds_by_usage: Vec<UsageSeconds>,
    pub microphone_seconds: u32,
    #[serde(deserialize_with = "required_nullable")]
    pub finding: Option<ReportedAiFinding>,
}

impl AppReport {
    fn of(app: AppOverTheSession, policy: Option<Policy>) -> Self {
        AppReport {
            name: app.name,
            icon: app.icon,
            usage_at_the_end: app.usage_at_the_end,
            usage_at_the_end_label: app.usage_at_the_end.label().to_string(),
            seconds_by_usage: UsageSeconds::of_each_usage(&app.seconds_by_usage),
            microphone_seconds: app.microphone_seconds,
            finding: app.finding.map(|finding| ReportedAiFinding::of(finding, policy)),
        }
    }

    fn without_what_was_found(app: AppOverTheSession) -> Self {
        AppReport { icon: None, finding: None, ..AppReport::of(app, None) }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ReportedAiFinding {
    pub level: AiFindingLevel,
    pub label: String,
    pub is_within_policy: bool,
    pub evidence: Vec<EvidenceLine>,
}

impl ReportedAiFinding {
    fn of(finding: AiFinding, policy: Option<Policy>) -> Self {
        ReportedAiFinding {
            level: finding.level,
            label: finding.label,
            is_within_policy: is_within(policy, finding.level),
            evidence: finding.evidence,
        }
    }
}

fn is_within(policy: Option<Policy>, level: AiFindingLevel) -> bool {
    policy.is_some_and(|policy| policy.allows(level))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera_and_microphone::{CameraAndMicrophoneFinding, CameraAndMicrophoneLevel, SoftwareDevices};
    use crate::small_image::examples::PNG_OF_ONE_PIXEL;

    const AS_SPECIFIED: &str = include_str!("../../../fixtures/formats/report.json");
    const AS_VERSION_ONE_SPECIFIED_IT: &str = include_str!("../../../fixtures/formats/report-version-1.json");
    const AS_VERSION_TWO_SPECIFIED_IT: &str = include_str!("../../../fixtures/formats/report-version-2.json");
    const STATING_NOTHING: &str = r#"{"cameras": [], "soundInputs": [], "programsByName": [], "finding": null}"#;

    fn stating_nothing() -> serde_json::Value {
        serde_json::from_str(STATING_NOTHING).unwrap()
    }

    fn as_specified() -> serde_json::Value {
        serde_json::from_str(AS_SPECIFIED).unwrap()
    }

    #[test]
    fn the_report_in_the_specification_is_read_and_written_back_field_for_field() {
        let report: SessionReport = serde_json::from_str(AS_SPECIFIED).unwrap();
        assert_eq!(report.session.seconds_covered, 2569);
        assert_eq!(report.apps[0].microphone_seconds, 1802);
        assert_eq!(report.apps[0].finding.as_ref().unwrap().evidence[2].measure, None);
        assert_eq!(report.version, ReportVersion::WithCameraAndMicrophoneFinding);
        let stated = report.camera_and_microphone.as_ref().unwrap();
        assert_eq!(stated.cameras[0].note, None);
        assert_eq!(stated.sound_inputs[0].app, "Meeting");
        assert_eq!(
            stated.finding,
            Some(CameraAndMicrophoneFinding::new(
                CameraAndMicrophoneLevel::SoftwareDeviceUse,
                SoftwareDevices::Microphone
            ))
        );
        assert_eq!(serde_json::to_value(&report).unwrap(), as_specified());
    }

    #[test]
    fn a_report_of_version_two_is_read_and_written_back_field_for_field_with_no_camera_and_microphone_finding() {
        let as_it_was: serde_json::Value = serde_json::from_str(AS_VERSION_TWO_SPECIFIED_IT).unwrap();
        let report: SessionReport = serde_json::from_str(AS_VERSION_TWO_SPECIFIED_IT).unwrap();
        assert_eq!(report.version, ReportVersion::WithCameraAndMicrophone);
        let stated = report.camera_and_microphone.as_ref().unwrap();
        assert_eq!(stated.finding, None);
        assert_eq!(stated.sound_inputs[0].app, "Meeting");
        let written_back = serde_json::to_value(&report).unwrap();
        assert_eq!(written_back, as_it_was);
        assert!(written_back["cameraAndMicrophone"].get("finding").is_none());
    }

    #[test]
    fn the_report_of_version_two_is_the_one_of_version_three_without_its_camera_and_microphone_finding() {
        let mut without_the_finding = as_specified();
        without_the_finding["cameraAndMicrophone"].as_object_mut().unwrap().remove("finding");
        without_the_finding["version"] = 2.into();
        let as_it_was: serde_json::Value = serde_json::from_str(AS_VERSION_TWO_SPECIFIED_IT).unwrap();
        assert_eq!(without_the_finding, as_it_was);
    }

    #[test]
    fn a_report_of_version_one_is_read_and_written_back_field_for_field_with_no_camera_and_microphone_part() {
        let as_it_was: serde_json::Value = serde_json::from_str(AS_VERSION_ONE_SPECIFIED_IT).unwrap();
        let report: SessionReport = serde_json::from_str(AS_VERSION_ONE_SPECIFIED_IT).unwrap();
        assert_eq!(report.version, ReportVersion::First);
        assert_eq!(report.camera_and_microphone, None);
        assert_eq!(report.apps[0].microphone_seconds, 1802);
        let written_back = serde_json::to_value(&report).unwrap();
        assert_eq!(written_back, as_it_was);
        assert!(written_back.get("cameraAndMicrophone").is_none());
    }

    #[test]
    fn the_report_of_version_one_is_the_one_of_version_two_without_its_camera_and_microphone_part() {
        let mut without_the_part: serde_json::Value = serde_json::from_str(AS_VERSION_TWO_SPECIFIED_IT).unwrap();
        without_the_part.as_object_mut().unwrap().remove("cameraAndMicrophone");
        without_the_part["version"] = 1.into();
        let as_it_was: serde_json::Value = serde_json::from_str(AS_VERSION_ONE_SPECIFIED_IT).unwrap();
        assert_eq!(without_the_part, as_it_was);
    }

    #[test]
    fn each_version_carries_the_camera_and_microphone_part_exactly_when_it_knows_it() {
        let refusal_of =
            |json: serde_json::Value| serde_json::from_value::<SessionReport>(json).unwrap_err().to_string();
        let mut version_one_with_the_part = as_specified();
        version_one_with_the_part["version"] = 1.into();
        assert!(refusal_of(version_one_with_the_part).contains("cameraAndMicrophone is not a field version 1 knows"));
        let mut version_three_without_it = as_specified();
        version_three_without_it.as_object_mut().unwrap().remove("cameraAndMicrophone");
        assert!(refusal_of(version_three_without_it.clone()).contains("cameraAndMicrophone is missing"));
        version_three_without_it["version"] = 2.into();
        assert!(refusal_of(version_three_without_it).contains("cameraAndMicrophone is missing"));
        let mut version_three_with_a_null = as_specified();
        version_three_with_a_null["cameraAndMicrophone"] = serde_json::Value::Null;
        assert!(refusal_of(version_three_with_a_null).contains("cameraAndMicrophone is missing"));
    }

    #[test]
    fn each_version_carries_the_camera_and_microphone_finding_exactly_when_it_knows_it() {
        let refusal_of =
            |json: serde_json::Value| serde_json::from_value::<SessionReport>(json).unwrap_err().to_string();
        let mut version_two_with_the_finding = as_specified();
        version_two_with_the_finding["version"] = 2.into();
        assert!(refusal_of(version_two_with_the_finding.clone())
            .contains("cameraAndMicrophone.finding is not a field version 2 knows"));
        version_two_with_the_finding["cameraAndMicrophone"]["finding"] = serde_json::Value::Null;
        assert!(
            refusal_of(version_two_with_the_finding).contains("not a field version 2 knows"),
            "a null is a finding stated"
        );
        let mut version_three_without_it = as_specified();
        version_three_without_it["cameraAndMicrophone"].as_object_mut().unwrap().remove("finding");
        assert!(refusal_of(version_three_without_it)
            .contains("cameraAndMicrophone.finding is missing, and version 3 always states it"));
        let mut version_three_with_none = as_specified();
        version_three_with_none["cameraAndMicrophone"]["finding"] = serde_json::Value::Null;
        let report: SessionReport = serde_json::from_value(version_three_with_none.clone()).unwrap();
        assert_eq!(report.camera_and_microphone.as_ref().unwrap().finding, None);
        assert_eq!(serde_json::to_value(&report).unwrap(), version_three_with_none, "the null is written back");
    }

    #[test]
    fn a_rehearsal_that_carries_a_camera_or_microphone_line_is_refused() {
        let mut rehearsal = as_specified();
        rehearsal["session"]["isRehearsal"] = true.into();
        rehearsal["apps"][0]["finding"] = serde_json::Value::Null;
        rehearsal["apps"][0]["icon"] = serde_json::Value::Null;
        let refusal = serde_json::from_value::<SessionReport>(rehearsal.clone()).unwrap_err();
        assert!(refusal.to_string().contains("cameraAndMicrophone must state nothing"), "{refusal}");
        rehearsal["cameraAndMicrophone"]["cameras"] = serde_json::json!([]);
        assert!(serde_json::from_value::<SessionReport>(rehearsal.clone()).is_err(), "a microphone line is left");
        rehearsal["cameraAndMicrophone"]["soundInputs"] = serde_json::json!([]);
        let refusal = serde_json::from_value::<SessionReport>(rehearsal.clone()).unwrap_err();
        assert!(refusal.to_string().contains("no finding"), "the finding is left: {refusal}");
        rehearsal["cameraAndMicrophone"]["finding"] = serde_json::Value::Null;
        assert!(serde_json::from_value::<SessionReport>(rehearsal.clone()).is_ok());
        rehearsal["cameraAndMicrophone"]["programsByName"] = serde_json::json!([{"app": "Voicemod", "lines": []}]);
        assert!(serde_json::from_value::<SessionReport>(rehearsal).is_err(), "a program by name is left");
    }

    #[test]
    fn a_rehearsal_with_no_invitation_and_an_app_with_no_finding_and_no_icon_writes_them_as_null() {
        let mut json = as_specified();
        json["invitation"] = serde_json::Value::Null;
        json["session"]["isRehearsal"] = true.into();
        json["apps"][0]["finding"] = serde_json::Value::Null;
        json["apps"][0]["icon"] = serde_json::Value::Null;
        json["cameraAndMicrophone"] = stating_nothing();
        let report: SessionReport = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(report.invitation, None);
        assert_eq!(serde_json::to_value(&report).unwrap(), json);
    }

    #[test]
    fn a_version_or_a_field_that_is_not_known_is_refused_at_every_depth() {
        let refused = |change: fn(&mut serde_json::Value)| {
            let mut json = as_specified();
            change(&mut json);
            serde_json::from_value::<SessionReport>(json).is_err()
        };
        assert!(refused(|report| report["version"] = 4.into()));
        assert!(refused(|report| report["version"] = 0.into()));
        assert!(refused(|report| report["cameraAndMicrophone"]["screens"] = 0.into()));
        assert!(refused(|report| report["cameraAndMicrophone"]["finding"]["score"] = 0.into()));
        assert!(refused(|report| report["cameraAndMicrophone"]["finding"]["level"] = "aiUse".into()));
        assert!(refused(|report| report["cameraAndMicrophone"]["cameras"][0]["frames"] = 0.into()));
        assert!(refused(|report| report["cameraAndMicrophone"]["soundInputs"][0]["sound"] = 0.into()));
        assert!(refused(|report| report["cameraAndMicrophone"]["soundInputs"][0]["lines"][0]["heard"] = 0.into()));
        assert!(refused(|report| report["score"] = 7.into()));
        assert!(refused(|report| report["session"]["screenshots"] = 0.into()));
        assert!(refused(|report| report["writtenBy"]["signedBy"] = "Apple".into()));
        assert!(refused(|report| report["notCovered"][0]["severity"] = "high".into()));
        assert!(refused(|report| report["apps"][0]["windowTitle"] = "x".into()));
        assert!(refused(|report| report["apps"][0]["secondsByUsage"][0]["share"] = 1.into()));
        assert!(refused(|report| report["apps"][0]["finding"]["proof"] = true.into()));
        assert!(refused(|report| report["timeline"][0]["url"] = "x".into()));
    }

    #[test]
    fn a_missing_field_is_refused_and_no_field_has_a_default_at_every_depth() {
        let fields_by_holder: [(&str, &[&str]); 12] = [
            (
                "",
                &[
                    "version",
                    "invitation",
                    "session",
                    "writtenBy",
                    "notCovered",
                    "apps",
                    "cameraAndMicrophone",
                    "partsOfTheOperatingSystemLeftOut",
                    "timeline",
                ],
            ),
            ("/cameraAndMicrophone", &["cameras", "soundInputs", "programsByName", "finding"]),
            ("/cameraAndMicrophone/finding", &["level", "label", "softwareDevices"]),
            ("/cameraAndMicrophone/cameras/0", &["seen", "measure", "note"]),
            ("/cameraAndMicrophone/soundInputs/0", &["app", "lines"]),
            ("/cameraAndMicrophone/soundInputs/0/lines/0", &["seen", "measure", "note"]),
            ("/session", &["startedAt", "endedAt", "endedBy", "isRehearsal", "secondsCovered"]),
            ("/writtenBy", &["version", "build"]),
            ("/notCovered/0", &["what", "detail"]),
            (
                "/apps/0",
                &[
                    "name",
                    "icon",
                    "usageAtTheEnd",
                    "usageAtTheEndLabel",
                    "secondsByUsage",
                    "microphoneSeconds",
                    "finding",
                ],
            ),
            ("/apps/0/secondsByUsage/0", &["usage", "label", "seconds"]),
            ("/apps/0/finding", &["level", "label", "isWithinPolicy", "evidence"]),
        ];
        for (holder, fields) in fields_by_holder {
            for field in fields {
                let mut json = as_specified();
                json.pointer_mut(holder).unwrap().as_object_mut().unwrap().remove(*field);
                let refusal = serde_json::from_value::<SessionReport>(json).unwrap_err();
                assert!(refusal.to_string().contains(field), "{holder} without {field}: {refusal}");
            }
        }
    }

    #[test]
    fn a_report_that_is_not_a_rehearsal_needs_an_invitation() {
        let mut json = as_specified();
        json["invitation"] = serde_json::Value::Null;
        let refusal = serde_json::from_value::<SessionReport>(json).unwrap_err();
        assert!(refusal.to_string().contains("needs an invitation"), "{refusal}");
    }

    #[test]
    fn a_finding_the_policy_table_places_differently_is_refused() {
        let mut json = as_specified();
        json["apps"][0]["finding"]["isWithinPolicy"] = true.into();
        let refusal = serde_json::from_value::<SessionReport>(json).unwrap_err();
        assert!(refusal.to_string().contains("Helper must have isWithinPolicy false"), "{refusal}");
    }

    #[test]
    fn a_rehearsal_that_carries_a_finding_is_refused_with_an_invitation_or_with_none() {
        let mut rehearsal = as_specified();
        rehearsal["session"]["isRehearsal"] = true.into();
        let refusal = serde_json::from_value::<SessionReport>(rehearsal.clone()).unwrap_err();
        assert!(refusal.to_string().contains("Helper must have no finding"), "{refusal}");
        rehearsal["invitation"] = serde_json::Value::Null;
        assert!(serde_json::from_value::<SessionReport>(rehearsal.clone()).is_err());
        rehearsal["apps"][0]["finding"] = serde_json::Value::Null;
        rehearsal["apps"][0]["icon"] = serde_json::Value::Null;
        rehearsal["cameraAndMicrophone"] = stating_nothing();
        assert!(serde_json::from_value::<SessionReport>(rehearsal).is_ok());
    }

    #[test]
    fn an_app_with_no_finding_is_refused_an_icon() {
        let mut json = as_specified();
        json["apps"][0]["icon"] = format!("data:image/png;base64,{PNG_OF_ONE_PIXEL}").into();
        assert!(serde_json::from_value::<SessionReport>(json.clone()).is_ok());
        json["apps"][0]["finding"] = serde_json::Value::Null;
        let refusal = serde_json::from_value::<SessionReport>(json).unwrap_err();
        assert!(refusal.to_string().contains("Helper must have no icon"), "{refusal}");
    }

    #[test]
    fn a_report_states_which_sapiens_wrote_it_as_the_closing_said() {
        let report: SessionReport = serde_json::from_str(AS_SPECIFIED).unwrap();
        assert_eq!(report.written_by, ReportWriter::stating("0.1", "1").unwrap());
        let mut json = as_specified();
        json["writtenBy"]["build"] = "1 (signed by Apple)".into();
        let refusal = serde_json::from_value::<SessionReport>(json).unwrap_err();
        assert!(refusal.to_string().contains("writtenBy.build must be 1 to 40"), "{refusal}");
    }

    #[test]
    fn a_timeline_stretch_that_runs_backwards_is_refused() {
        let mut json = as_specified();
        json["timeline"][0]["fromSecond"] = 9.into();
        json["timeline"][0]["toSecond"] = 2.into();
        assert!(serde_json::from_value::<SessionReport>(json).is_err());
    }
}
