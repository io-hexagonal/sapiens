// SPDX-License-Identifier: AGPL-3.0-only
use std::fmt;

use serde::{Deserialize, Serialize};

const MOST_CHARACTERS: usize = 40;
const MARKS_A_VERSION_MAY_HOLD: &str = ".+_-";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", try_from = "ReportWriterFields")]
pub struct ReportWriter {
    version: String,
    build: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ReportWriterFields {
    version: String,
    build: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidReportWriter {
    field: &'static str,
}

impl fmt::Display for InvalidReportWriter {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "writtenBy.{} must be 1 to {MOST_CHARACTERS} letters, digits, dots, hyphens, underscores or plus signs",
            self.field
        )
    }
}

impl ReportWriter {
    /// # Errors
    /// Says which of the two is not a version as the format allows one.
    pub fn stating(version: &str, build: &str) -> Result<Self, InvalidReportWriter> {
        ReportWriter::try_from(ReportWriterFields { version: version.to_string(), build: build.to_string() })
    }
}

impl TryFrom<ReportWriterFields> for ReportWriter {
    type Error = InvalidReportWriter;

    fn try_from(fields: ReportWriterFields) -> Result<Self, Self::Error> {
        for (field, text) in [("version", &fields.version), ("build", &fields.build)] {
            if !is_a_version(text) {
                return Err(InvalidReportWriter { field });
            }
        }
        Ok(ReportWriter { version: fields.version, build: fields.build })
    }
}

fn is_a_version(text: &str) -> bool {
    (1..=MOST_CHARACTERS).contains(&text.len())
        && text
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || MARKS_A_VERSION_MAY_HOLD.contains(character))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(version: &str, build: &str) -> Result<ReportWriter, String> {
        serde_json::from_value(serde_json::json!({"version": version, "build": build}))
            .map_err(|refusal: serde_json::Error| refusal.to_string())
    }

    #[test]
    fn a_version_and_a_build_are_read_and_written_back_as_stated() {
        let writer = read("0.1", "1").unwrap();
        assert_eq!(serde_json::to_value(&writer).unwrap(), serde_json::json!({"version": "0.1", "build": "1"}));
        assert_eq!(ReportWriter::stating("0.1", "1"), Ok(writer));
        assert!(read("2.0.0-beta_3+mac", "2026.12.04").is_ok());
    }

    #[test]
    fn each_is_1_to_40_characters() {
        assert!(read(&"1".repeat(40), &"1".repeat(40)).is_ok());
        assert!(read("", "1").unwrap_err().contains("writtenBy.version must be 1 to 40"));
        assert!(read("0.1", "").unwrap_err().contains("writtenBy.build must be 1 to 40"));
        assert!(read(&"1".repeat(41), "1").is_err());
        assert!(read("0.1", &"1".repeat(41)).is_err());
    }

    #[test]
    fn each_holds_only_what_a_version_is_written_with() {
        for other in ["0.1 (signed by Apple)", "0,1", "0.1\n", "0.1é", "<b>1</b>"] {
            assert!(read(other, "1").is_err(), "{other}");
            assert!(read("0.1", other).is_err(), "{other}");
        }
    }

    #[test]
    fn a_missing_or_unknown_field_is_refused() {
        let read = |json: &str| serde_json::from_str::<ReportWriter>(json);
        assert!(read(r#"{"version": "0.1"}"#).is_err());
        assert!(read(r#"{"build": "1"}"#).is_err());
        assert!(read(r#"{"version": "0.1", "build": "1", "signedBy": "Apple"}"#).is_err());
    }
}
