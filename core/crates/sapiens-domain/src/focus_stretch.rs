// SPDX-License-Identifier: AGPL-3.0-only
use std::fmt;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", try_from = "FocusStretchFields")]
pub struct FocusStretch {
    pub app: String,
    pub from_second: u64,
    pub to_second: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct FocusStretchFields {
    app: String,
    from_second: u64,
    to_second: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StretchWithoutLength;

impl fmt::Display for StretchWithoutLength {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a stretch of the timeline must end after it starts")
    }
}

impl TryFrom<FocusStretchFields> for FocusStretch {
    type Error = StretchWithoutLength;

    fn try_from(fields: FocusStretchFields) -> Result<Self, Self::Error> {
        if fields.to_second <= fields.from_second {
            return Err(StretchWithoutLength);
        }
        Ok(FocusStretch { app: fields.app, from_second: fields.from_second, to_second: fields.to_second })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(from_second: u64, to_second: u64) -> Result<FocusStretch, String> {
        let json = format!(r#"{{"app": "Editor", "fromSecond": {from_second}, "toSecond": {to_second}}}"#);
        serde_json::from_str(&json).map_err(|refusal| refusal.to_string())
    }

    #[test]
    fn a_stretch_that_ends_after_it_starts_is_read() {
        let one_second = read(131, 132).unwrap();
        assert_eq!(one_second, FocusStretch { app: "Editor".into(), from_second: 131, to_second: 132 });
    }

    #[test]
    fn a_stretch_that_runs_backwards_or_has_no_length_is_refused() {
        assert!(read(9, 2).unwrap_err().contains("must end after it starts"));
        assert!(read(131, 131).unwrap_err().contains("must end after it starts"));
    }

    #[test]
    fn a_missing_or_unknown_field_is_refused() {
        let read = |json: &str| serde_json::from_str::<FocusStretch>(json);
        assert!(read(r#"{"fromSecond": 0, "toSecond": 1}"#).is_err());
        assert!(read(r#"{"app": "Editor", "toSecond": 1}"#).is_err());
        assert!(read(r#"{"app": "Editor", "fromSecond": 0}"#).is_err());
        assert!(read(r#"{"app": "Editor", "fromSecond": 0, "toSecond": 1, "url": "x"}"#).is_err());
    }
}
