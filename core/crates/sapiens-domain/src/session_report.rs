// SPDX-License-Identifier: AGPL-3.0-only
use serde::{Deserialize, Serialize};

use crate::blind_spot::BlindSpot;
use crate::evidence::{AiFinding, Assessment, Level};
use crate::evidence_line::EvidenceLine;
use crate::focus_stretch::FocusStretch;
use crate::format_version::FormatVersion;
use crate::invitation::Invitation;
use crate::policy::Policy;
use crate::required_nullable::required_nullable;
use crate::session_closing::{EndedBy, SessionClosing};
use crate::session_evidence::{AppOverTheSession, SessionEvidence};
use crate::session_opening::{InvitationMissing, SessionOpening};
use crate::utc_timestamp::UtcTimestamp;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", try_from = "SessionReportFields")]
pub struct SessionReport {
    pub version: FormatVersion,
    pub invitation: Option<Invitation>,
    pub session: SessionSummary,
    pub not_covered: Vec<BlindSpot>,
    pub apps: Vec<AppReport>,
    pub timeline: Vec<FocusStretch>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SessionReportFields {
    version: FormatVersion,
    #[serde(deserialize_with = "required_nullable")]
    invitation: Option<Invitation>,
    session: SessionSummary,
    not_covered: Vec<BlindSpot>,
    apps: Vec<AppReport>,
    timeline: Vec<FocusStretch>,
}

impl TryFrom<SessionReportFields> for SessionReport {
    type Error = InvitationMissing;

    fn try_from(fields: SessionReportFields) -> Result<Self, Self::Error> {
        if fields.invitation.is_none() && !fields.session.is_rehearsal {
            return Err(InvitationMissing);
        }
        Ok(SessionReport {
            version: fields.version,
            invitation: fields.invitation,
            session: fields.session,
            not_covered: fields.not_covered,
            apps: fields.apps,
            timeline: fields.timeline,
        })
    }
}

impl SessionReport {
    pub fn of(opening: &SessionOpening, closing: SessionClosing, evidence: SessionEvidence) -> Self {
        let policy = opening.invitation().map(Invitation::policy);
        SessionReport {
            version: FormatVersion,
            invitation: opening.invitation().cloned(),
            session: SessionSummary {
                started_at: opening.started_at().clone(),
                ended_at: closing.ended_at,
                ended_by: closing.ended_by,
                is_rehearsal: opening.is_rehearsal(),
                seconds_covered: evidence.seconds_covered,
            },
            not_covered: evidence.not_covered,
            apps: evidence.apps.into_iter().map(|app| AppReport::of(app, policy)).collect(),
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
    pub usage: Assessment,
    pub usage_label: String,
    pub seconds_by_usage: Vec<UsageSeconds>,
    pub microphone_seconds: u32,
    #[serde(deserialize_with = "required_nullable")]
    pub finding: Option<SessionFinding>,
}

impl AppReport {
    fn of(app: AppOverTheSession, policy: Option<Policy>) -> Self {
        let seconds_by_usage = app
            .seconds_by_usage
            .iter()
            .map(|(usage, seconds)| UsageSeconds { usage: *usage, label: usage.label().to_string(), seconds: *seconds })
            .collect();
        AppReport {
            name: app.name,
            usage: app.usage,
            usage_label: app.usage.label().to_string(),
            seconds_by_usage,
            microphone_seconds: app.microphone_seconds,
            finding: app.finding.map(|finding| SessionFinding::of(finding, policy)),
        }
    }

    pub fn seconds_in(&self, usage: Assessment) -> u32 {
        let in_that_use = self.seconds_by_usage.iter().filter(|total| total.usage == usage);
        in_that_use.map(|total| total.seconds).fold(0, u32::saturating_add)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UsageSeconds {
    pub usage: Assessment,
    pub label: String,
    pub seconds: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SessionFinding {
    pub level: Level,
    pub label: String,
    pub is_within_policy: bool,
    pub evidence: Vec<EvidenceLine>,
}

impl SessionFinding {
    fn of(finding: AiFinding, policy: Option<Policy>) -> Self {
        SessionFinding {
            level: finding.level,
            label: finding.label,
            is_within_policy: policy.is_some_and(|policy| policy.allows(finding.level)),
            evidence: finding.evidence,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AS_SPECIFIED: &str = r#"{
      "version": 1,
      "invitation": { "version": 1, "id": "q3J8m0Yw2bq1sVfXkT9cUA", "company": "Northwind", "interviewer": "Dana Okafor", "title": "Senior engineer interview", "startsAt": "2026-12-04T10:00:00Z", "minutes": 45, "policy": "notAllowed", "level": "standard" },
      "session": {
        "startedAt": "2026-12-04T10:02:11Z",
        "endedAt": "2026-12-04T10:45:00Z",
        "endedBy": "schedule",
        "isRehearsal": false,
        "secondsCovered": 2569
      },
      "notCovered": [
        { "what": "A second display", "detail": "Connected. What it shows cannot be known." }
      ],
      "apps": [
        {
          "name": "Helper",
          "usage": "background",
          "usageLabel": "Background activity",
          "secondsByUsage": [ { "usage": "background", "label": "Background activity", "seconds": 1860 } ],
          "microphoneSeconds": 1802,
          "finding": {
            "level": "hiddenAssistant",
            "label": "Likely hidden AI assistant",
            "isWithinPolicy": false,
            "evidence": [
              { "seen": "Contacted listed AI services", "measure": "OpenAI, Deepgram" },
              { "seen": "Had windows that screen capture cannot see", "measure": "28m 10s" },
              { "seen": "Not signed by any developer", "measure": null }
            ]
          }
        }
      ],
      "timeline": [
        { "app": "Meeting", "fromSecond": 0, "toSecond": 131 },
        { "app": "Editor", "fromSecond": 131, "toSecond": 2569 }
      ]
    }"#;

    fn as_specified() -> serde_json::Value {
        serde_json::from_str(AS_SPECIFIED).unwrap()
    }

    #[test]
    fn the_report_in_the_specification_is_read_and_written_back_field_for_field() {
        let report: SessionReport = serde_json::from_str(AS_SPECIFIED).unwrap();
        assert_eq!(report.session.seconds_covered, 2569);
        assert_eq!(report.apps[0].microphone_seconds, 1802);
        assert_eq!(report.apps[0].finding.as_ref().unwrap().evidence[2].measure, None);
        assert_eq!(serde_json::to_value(&report).unwrap(), as_specified());
    }

    #[test]
    fn a_rehearsal_with_no_invitation_and_no_finding_writes_them_as_null() {
        let mut json = as_specified();
        json["invitation"] = serde_json::Value::Null;
        json["session"]["isRehearsal"] = true.into();
        json["apps"][0]["finding"] = serde_json::Value::Null;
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
        assert!(refused(|report| report["version"] = 2.into()));
        assert!(refused(|report| report["score"] = 7.into()));
        assert!(refused(|report| report["session"]["screenshots"] = 0.into()));
        assert!(refused(|report| report["notCovered"][0]["severity"] = "high".into()));
        assert!(refused(|report| report["apps"][0]["windowTitle"] = "x".into()));
        assert!(refused(|report| report["apps"][0]["secondsByUsage"][0]["share"] = 1.into()));
        assert!(refused(|report| report["apps"][0]["finding"]["proof"] = true.into()));
        assert!(refused(|report| report["timeline"][0]["url"] = "x".into()));
    }

    #[test]
    fn a_missing_field_is_refused_and_no_field_has_a_default_at_every_depth() {
        let fields_by_holder: [(&str, &[&str]); 6] = [
            ("", &["version", "invitation", "session", "notCovered", "apps", "timeline"]),
            ("/session", &["startedAt", "endedAt", "endedBy", "isRehearsal", "secondsCovered"]),
            ("/notCovered/0", &["what", "detail"]),
            ("/apps/0", &["name", "usage", "usageLabel", "secondsByUsage", "microphoneSeconds", "finding"]),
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
    fn a_timeline_stretch_that_runs_backwards_is_refused() {
        let mut json = as_specified();
        json["timeline"][0]["fromSecond"] = 9.into();
        json["timeline"][0]["toSecond"] = 2.into();
        assert!(serde_json::from_value::<SessionReport>(json).is_err());
    }

    #[test]
    fn seconds_in_one_kind_of_use_are_read_from_the_totals() {
        let report: SessionReport = serde_json::from_str(AS_SPECIFIED).unwrap();
        assert_eq!(report.apps[0].seconds_in(Assessment::Background), 1860);
        assert_eq!(report.apps[0].seconds_in(Assessment::ActiveUse), 0);
    }
}
