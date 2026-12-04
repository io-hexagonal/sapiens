// SPDX-License-Identifier: AGPL-3.0-only
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::base64url;
use crate::email_address::EmailAddress;
use crate::invitation_version::InvitationVersion;
use crate::logo::Logo;
use crate::observation_level::ObservationLevel;
use crate::policy::Policy;
use crate::report_key::ReportKey;
use crate::required_nullable::required_nullable;
use crate::utc_timestamp::UtcTimestamp;

const BYTE_COUNT_OF_AN_INVITATION_ID: usize = 16;
const MOST_CHARACTERS_SHOWN: usize = 120;
const FEWEST_MINUTES: u32 = 5;
const MOST_MINUTES: u32 = 480;
const SECONDS_IN_A_MINUTE: u64 = 60;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", try_from = "InvitationFields")]
pub struct Invitation {
    version: InvitationVersion,
    id: String,
    #[serde(skip_serializing)]
    id_bytes: [u8; BYTE_COUNT_OF_AN_INVITATION_ID],
    company: String,
    logo: Option<Logo>,
    interviewer: String,
    interviewer_email: EmailAddress,
    title: String,
    starts_at: UtcTimestamp,
    minutes: u32,
    policy: Policy,
    level: ObservationLevel,
    report_key: ReportKey,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct InvitationFields {
    version: InvitationVersion,
    id: String,
    company: String,
    #[serde(deserialize_with = "required_nullable")]
    logo: Option<Logo>,
    interviewer: String,
    interviewer_email: EmailAddress,
    title: String,
    starts_at: UtcTimestamp,
    minutes: u32,
    policy: Policy,
    level: ObservationLevel,
    report_key: ReportKey,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidInvitation {
    Id,
    TextLength { field: &'static str },
    Minutes,
}

impl fmt::Display for InvalidInvitation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InvalidInvitation::Id => {
                write!(formatter, "id must be {BYTE_COUNT_OF_AN_INVITATION_ID} bytes as base64url without padding")
            }
            InvalidInvitation::TextLength { field } => {
                write!(formatter, "{field} must be 1 to {MOST_CHARACTERS_SHOWN} characters")
            }
            InvalidInvitation::Minutes => write!(formatter, "minutes must be {FEWEST_MINUTES} to {MOST_MINUTES}"),
        }
    }
}

impl Invitation {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn id_bytes(&self) -> [u8; BYTE_COUNT_OF_AN_INVITATION_ID] {
        self.id_bytes
    }

    pub fn company(&self) -> &str {
        &self.company
    }

    pub fn interviewer(&self) -> &str {
        &self.interviewer
    }

    pub fn interviewer_email(&self) -> &EmailAddress {
        &self.interviewer_email
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn starts_at(&self) -> &UtcTimestamp {
        &self.starts_at
    }

    pub fn minutes(&self) -> u32 {
        self.minutes
    }

    pub fn seconds_a_session_lasts(&self) -> u64 {
        u64::from(self.minutes) * SECONDS_IN_A_MINUTE
    }

    pub fn report_key(&self) -> &ReportKey {
        &self.report_key
    }

    pub fn policy(&self) -> Policy {
        self.policy
    }

    pub fn level(&self) -> ObservationLevel {
        self.level
    }
}

impl TryFrom<InvitationFields> for Invitation {
    type Error = InvalidInvitation;

    fn try_from(fields: InvitationFields) -> Result<Self, Self::Error> {
        let id_bytes = base64url::decode(&fields.id)
            .and_then(|bytes| <[u8; BYTE_COUNT_OF_AN_INVITATION_ID]>::try_from(bytes).ok())
            .ok_or(InvalidInvitation::Id)?;
        let shown = [("company", &fields.company), ("interviewer", &fields.interviewer), ("title", &fields.title)];
        for (field, text) in shown {
            if !(1..=MOST_CHARACTERS_SHOWN).contains(&text.chars().count()) {
                return Err(InvalidInvitation::TextLength { field });
            }
        }
        if !(FEWEST_MINUTES..=MOST_MINUTES).contains(&fields.minutes) {
            return Err(InvalidInvitation::Minutes);
        }
        Ok(Invitation {
            version: fields.version,
            id: fields.id,
            id_bytes,
            company: fields.company,
            logo: fields.logo,
            interviewer: fields.interviewer,
            interviewer_email: fields.interviewer_email,
            title: fields.title,
            starts_at: fields.starts_at,
            minutes: fields.minutes,
            policy: fields.policy,
            level: fields.level,
            report_key: fields.report_key,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AS_SPECIFIED: &str = include_str!("../../../fixtures/formats/invitation.json");

    fn read(json: &str) -> Result<Invitation, String> {
        serde_json::from_str(json).map_err(|refusal| refusal.to_string())
    }

    fn with(field: &str, value: &serde_json::Value) -> Result<Invitation, String> {
        let mut invitation: serde_json::Value = serde_json::from_str(AS_SPECIFIED).unwrap();
        invitation[field] = value.clone();
        read(&invitation.to_string())
    }

    fn text_of_length(characters: usize) -> serde_json::Value {
        "é".repeat(characters).into()
    }

    #[test]
    fn the_invitation_in_the_specification_is_read_and_written_back_field_for_field() {
        let invitation = read(AS_SPECIFIED).unwrap();
        assert_eq!(invitation.policy(), Policy::NotAllowed);
        let written = serde_json::to_value(&invitation).unwrap();
        assert_eq!(written, serde_json::from_str::<serde_json::Value>(AS_SPECIFIED).unwrap());
    }

    #[test]
    fn a_session_lasts_the_minutes_of_its_invitation_in_seconds() {
        assert_eq!(read(AS_SPECIFIED).unwrap().seconds_a_session_lasts(), 45 * 60);
        assert_eq!(with("minutes", &5.into()).unwrap().seconds_a_session_lasts(), 300);
        assert_eq!(with("minutes", &480.into()).unwrap().seconds_a_session_lasts(), 28_800);
    }

    #[test]
    fn a_version_other_than_one_is_refused() {
        assert!(with("version", &2.into()).unwrap_err().contains("version 2 is not known"));
        assert!(with("version", &0.into()).is_err());
    }

    #[test]
    fn a_field_the_format_does_not_have_is_refused() {
        assert!(with("recordScreen", &true.into()).unwrap_err().contains("recordScreen"));
    }

    #[test]
    fn a_missing_field_is_refused_and_no_field_has_a_default() {
        let all: serde_json::Value = serde_json::from_str(AS_SPECIFIED).unwrap();
        for field in all.as_object().unwrap().keys() {
            let mut without = all.clone();
            without.as_object_mut().unwrap().remove(field);
            assert!(read(&without.to_string()).unwrap_err().contains(field.as_str()), "{field}");
        }
    }

    #[test]
    fn the_id_is_sixteen_bytes_as_base64url_without_padding() {
        let invitation = with("id", &"q3J8m0Yw2bq1sVfXkT9cUA".into()).unwrap();
        assert_eq!(invitation.id_bytes()[..], base64url::decode("q3J8m0Yw2bq1sVfXkT9cUA").unwrap()[..]);
        let refused = [
            "",
            "q3J8m0Yw2bq1sVfXkT9c",
            "q3J8m0Yw2bq1sVfXkT9cUAAA",
            "q3J8m0Yw2bq1sVfXkT9cUA==",
            "q3J8m0Yw2bq1sVfXkT9cU+",
        ];
        for id in refused {
            assert!(with("id", &id.into()).unwrap_err().contains("id must be 16 bytes"), "{id}");
        }
    }

    #[test]
    fn what_is_shown_to_the_candidate_is_1_to_120_characters() {
        for field in ["company", "interviewer", "title"] {
            assert!(with(field, &text_of_length(1)).is_ok(), "{field}");
            assert!(with(field, &text_of_length(120)).is_ok(), "{field}");
            let too_short = with(field, &text_of_length(0)).unwrap_err();
            assert!(too_short.contains(&format!("{field} must be 1 to 120 characters")), "{too_short}");
            assert!(with(field, &text_of_length(121)).is_err(), "{field}");
        }
    }

    #[test]
    fn the_session_may_run_5_to_480_minutes() {
        assert!(with("minutes", &5.into()).is_ok());
        assert!(with("minutes", &480.into()).is_ok());
        assert!(with("minutes", &4.into()).unwrap_err().contains("minutes must be 5 to 480"));
        assert!(with("minutes", &481.into()).is_err());
        assert!(with("minutes", &(-45).into()).is_err());
    }

    #[test]
    fn the_logo_is_a_checked_image_or_null() {
        let png = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP4z8DwHwAFAAH/q842iQAAAABJRU5ErkJggg==";
        assert_eq!(serde_json::to_value(with("logo", &png.into()).unwrap()).unwrap()["logo"], png);
        assert_eq!(
            serde_json::to_value(with("logo", &serde_json::Value::Null).unwrap()).unwrap()["logo"],
            serde_json::Value::Null
        );
        assert!(with("logo", &"data:image/svg+xml;base64,PHN2Zy8+".into())
            .unwrap_err()
            .contains("logo must be an image/png"));
        assert!(with("logo", &"".into()).is_err());
    }

    #[test]
    fn the_interviewers_email_is_an_address_a_report_can_be_sent_to() {
        assert!(with("interviewerEmail", &"dana@northwind.example".into()).is_ok());
        let refusal = with("interviewerEmail", &"Dana Okafor".into()).unwrap_err();
        assert!(refusal.contains("an email address is a name"), "{refusal}");
        assert!(with("interviewerEmail", &serde_json::Value::Null).is_err());
    }

    #[test]
    fn the_report_key_is_an_uncompressed_point_as_base64url() {
        let refusal = with("reportKey", &"q3J8m0Yw2bq1sVfXkT9cUA".into()).unwrap_err();
        assert!(refusal.contains("reportKey must be the 65 bytes"), "{refusal}");
        assert!(with("reportKey", &serde_json::Value::Null).is_err());
    }

    #[test]
    fn the_start_is_a_time_in_utc() {
        assert!(with("startsAt", &"2026-12-04T10:00:00+01:00".into()).unwrap_err().contains("not a time in UTC"));
    }

    #[test]
    fn the_policy_and_the_level_are_chosen_from_the_named_values() {
        for policy in ["notAllowed", "allowedIfDisclosed", "allowed"] {
            assert!(with("policy", &policy.into()).is_ok(), "{policy}");
        }
        assert!(with("policy", &"".into()).is_err());
        assert!(with("policy", &serde_json::Value::Null).is_err());
        assert_eq!(serde_json::to_value(with("level", &"full".into()).unwrap()).unwrap()["level"], "full");
        assert!(with("level", &"maximum".into()).is_err());
    }
}
