// SPDX-License-Identifier: AGPL-3.0-only
use serde::{Deserialize, Serialize};

use crate::utc_timestamp::UtcTimestamp;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum EndedBy {
    Schedule,
    Candidate,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SessionClosing {
    pub ended_at: UtcTimestamp,
    pub ended_by: EndedBy,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_session_ends_on_schedule_or_by_the_candidate() {
        let closing: SessionClosing =
            serde_json::from_str(r#"{"endedAt": "2026-12-04T10:45:00Z", "endedBy": "schedule"}"#).unwrap();
        assert_eq!(closing.ended_by, EndedBy::Schedule);
        assert_eq!(closing.ended_at.as_str(), "2026-12-04T10:45:00Z");
        assert_eq!(serde_json::to_string(&EndedBy::Candidate).unwrap(), "\"candidate\"");
    }

    #[test]
    fn anything_else_is_refused() {
        let read = |json: &str| serde_json::from_str::<SessionClosing>(json);
        assert!(read(r#"{"endedAt": "2026-12-04T10:45:00Z", "endedBy": "interviewer"}"#).is_err());
        assert!(read(r#"{"endedAt": "2026-12-04T10:45:00Z"}"#).is_err());
        assert!(read(r#"{"endedBy": "schedule"}"#).is_err());
        assert!(read(r#"{"endedAt": "soon", "endedBy": "schedule"}"#).is_err());
        assert!(read(r#"{"endedAt": "2026-12-04T10:45:00Z", "endedBy": "schedule", "reason": "x"}"#).is_err());
    }
}
