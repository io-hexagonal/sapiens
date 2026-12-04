// SPDX-License-Identifier: AGPL-3.0-only
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::invitation::Invitation;
use crate::observation_level::ObservationLevel;
use crate::required_nullable::required_nullable;
use crate::utc_timestamp::UtcTimestamp;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", try_from = "SessionOpeningFields")]
pub struct SessionOpening {
    invitation: Option<Invitation>,
    started_at: UtcTimestamp,
    is_rehearsal: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SessionOpeningFields {
    #[serde(deserialize_with = "required_nullable")]
    invitation: Option<Invitation>,
    started_at: UtcTimestamp,
    is_rehearsal: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvitationMissing;

impl fmt::Display for InvitationMissing {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a session that is not a rehearsal needs an invitation")
    }
}

impl SessionOpening {
    pub fn invited(invitation: Invitation, started_at: UtcTimestamp) -> Self {
        SessionOpening { invitation: Some(invitation), started_at, is_rehearsal: false }
    }

    pub fn rehearsal(invitation: Option<Invitation>, started_at: UtcTimestamp) -> Self {
        SessionOpening { invitation, started_at, is_rehearsal: true }
    }

    pub fn invitation(&self) -> Option<&Invitation> {
        self.invitation.as_ref()
    }

    pub fn started_at(&self) -> &UtcTimestamp {
        &self.started_at
    }

    pub fn is_rehearsal(&self) -> bool {
        self.is_rehearsal
    }

    pub fn seconds_until_its_minutes_run_out(&self) -> Option<u64> {
        self.invitation.as_ref().filter(|_| !self.is_rehearsal).map(Invitation::seconds_a_session_lasts)
    }

    pub fn have_its_minutes_run_out(&self, seconds_since_it_started: u64) -> bool {
        self.seconds_until_its_minutes_run_out().is_some_and(|seconds| seconds_since_it_started >= seconds)
    }

    pub fn level(&self) -> ObservationLevel {
        self.invitation.as_ref().map_or(ObservationLevel::Standard, Invitation::level)
    }
}

impl TryFrom<SessionOpeningFields> for SessionOpening {
    type Error = InvitationMissing;

    fn try_from(fields: SessionOpeningFields) -> Result<Self, Self::Error> {
        match (fields.invitation, fields.is_rehearsal) {
            (invitation, true) => Ok(SessionOpening::rehearsal(invitation, fields.started_at)),
            (Some(invitation), false) => Ok(SessionOpening::invited(invitation, fields.started_at)),
            (None, false) => Err(InvitationMissing),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INVITATION: &str = include_str!("../../../fixtures/formats/invitation.json");

    fn read(invitation: &str, is_rehearsal: bool) -> Result<SessionOpening, String> {
        let json = format!(
            r#"{{"invitation": {invitation}, "startedAt": "2026-12-04T10:02:11Z", "isRehearsal": {is_rehearsal}}}"#
        );
        serde_json::from_str(&json).map_err(|refusal| refusal.to_string())
    }

    #[test]
    fn a_session_under_an_invitation_keeps_the_invitation_and_the_start() {
        let opening = read(INVITATION, false).unwrap();
        assert!(opening.invitation().is_some());
        assert_eq!(opening.started_at().as_str(), "2026-12-04T10:02:11Z");
        assert!(!opening.is_rehearsal());
    }

    #[test]
    fn a_rehearsal_may_run_with_an_invitation_or_with_none() {
        assert!(read(INVITATION, true).unwrap().is_rehearsal());
        let alone = read("null", true).unwrap();
        assert!(alone.is_rehearsal());
        assert_eq!(alone.invitation(), None);
    }

    #[test]
    fn a_session_is_observed_at_its_invitations_level_and_a_rehearsal_with_none_at_the_standard_level() {
        assert_eq!(read(INVITATION, false).unwrap().level(), ObservationLevel::Standard);
        let full = INVITATION.replace("\"level\": \"standard\"", "\"level\": \"full\"");
        assert_eq!(read(&full, true).unwrap().level(), ObservationLevel::Full);
        assert_eq!(read("null", true).unwrap().level(), ObservationLevel::Standard);
    }

    #[test]
    fn the_minutes_of_a_session_run_out_at_the_second_that_completes_them_and_not_one_before() {
        let opening = read(INVITATION, false).unwrap();
        assert_eq!(opening.seconds_until_its_minutes_run_out(), Some(45 * 60));
        assert!(!opening.have_its_minutes_run_out(0));
        assert!(!opening.have_its_minutes_run_out(45 * 60 - 1));
        assert!(opening.have_its_minutes_run_out(45 * 60));
        assert!(opening.have_its_minutes_run_out(u64::MAX));
    }

    #[test]
    fn the_minutes_of_a_rehearsal_never_run_out() {
        for rehearsal in [read(INVITATION, true).unwrap(), read("null", true).unwrap()] {
            assert_eq!(rehearsal.seconds_until_its_minutes_run_out(), None);
            assert!(!rehearsal.have_its_minutes_run_out(u64::MAX));
        }
    }

    #[test]
    fn a_session_that_is_not_a_rehearsal_needs_an_invitation() {
        assert!(read("null", false).unwrap_err().contains("needs an invitation"));
    }

    #[test]
    fn an_invitation_that_is_not_valid_is_refused_with_the_session() {
        let two_minutes = INVITATION.replace("\"minutes\": 45", "\"minutes\": 2");
        assert!(read(&two_minutes, false).unwrap_err().contains("minutes must be 5 to 480"));
    }

    #[test]
    fn a_misspelt_or_missing_field_is_refused() {
        let misspelt = r#"{"invitation": null, "startedAt": "2026-12-04T10:02:11Z", "rehearsal": true}"#;
        assert!(serde_json::from_str::<SessionOpening>(misspelt).is_err());
        let without_a_start = r#"{"invitation": null, "isRehearsal": true}"#;
        assert!(serde_json::from_str::<SessionOpening>(without_a_start).is_err());
        let with_a_local_start = r#"{"invitation": null, "startedAt": "10:02", "isRehearsal": true}"#;
        assert!(serde_json::from_str::<SessionOpening>(with_a_local_start).is_err());
    }

    #[test]
    fn a_missing_field_is_refused_and_no_field_has_a_default() {
        let whole: serde_json::Value =
            serde_json::from_str(r#"{"invitation": null, "startedAt": "2026-12-04T10:02:11Z", "isRehearsal": true}"#)
                .unwrap();
        assert!(serde_json::from_value::<SessionOpening>(whole.clone()).is_ok());
        for field in ["invitation", "startedAt", "isRehearsal"] {
            let mut without_it = whole.clone();
            without_it.as_object_mut().unwrap().remove(field);
            let refusal = serde_json::from_value::<SessionOpening>(without_it).unwrap_err();
            assert!(refusal.to_string().contains(field), "{field}: {refusal}");
        }
    }
}
