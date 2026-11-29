// SPDX-License-Identifier: AGPL-3.0-only
use serde::{Deserialize, Serialize};

use crate::report_writer::ReportWriter;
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
    pub written_by: ReportWriter,
}

#[cfg(test)]
mod tests {
    use super::*;

    const WRITTEN_BY: &str = r#""writtenBy": {"version": "0.1", "build": "1"}"#;

    fn read(the_rest: &str) -> Result<SessionClosing, serde_json::Error> {
        serde_json::from_str(&format!("{{{the_rest}}}"))
    }

    #[test]
    fn a_session_ends_on_schedule_or_by_the_candidate_and_says_which_sapiens_writes_its_report() {
        let closing =
            read(&format!(r#""endedAt": "2026-12-04T10:45:00Z", "endedBy": "schedule", {WRITTEN_BY}"#)).unwrap();
        assert_eq!(closing.ended_by, EndedBy::Schedule);
        assert_eq!(closing.ended_at.as_str(), "2026-12-04T10:45:00Z");
        assert_eq!(closing.written_by, ReportWriter::stating("0.1", "1").unwrap());
        assert_eq!(serde_json::to_string(&EndedBy::Candidate).unwrap(), "\"candidate\"");
    }

    #[test]
    fn anything_else_is_refused() {
        assert!(read(&format!(r#""endedAt": "2026-12-04T10:45:00Z", "endedBy": "interviewer", {WRITTEN_BY}"#)).is_err());
        assert!(read(&format!(r#""endedAt": "2026-12-04T10:45:00Z", {WRITTEN_BY}"#)).is_err());
        assert!(read(&format!(r#""endedBy": "schedule", {WRITTEN_BY}"#)).is_err());
        assert!(read(&format!(r#""endedAt": "soon", "endedBy": "schedule", {WRITTEN_BY}"#)).is_err());
        assert!(read(r#""endedAt": "2026-12-04T10:45:00Z", "endedBy": "schedule""#).is_err());
        assert!(read(&format!(
            r#""endedAt": "2026-12-04T10:45:00Z", "endedBy": "schedule", {WRITTEN_BY}, "reason": "x""#
        ))
        .is_err());
    }
}
