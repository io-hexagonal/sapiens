// SPDX-License-Identifier: AGPL-3.0-only
use serde::{Deserialize, Serialize};

use crate::evidence::short_duration;
use crate::required_nullable::required_nullable;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EvidenceLine {
    pub seen: String,
    #[serde(deserialize_with = "required_nullable")]
    pub measure: Option<String>,
}

impl EvidenceLine {
    pub(crate) fn stating(seen: impl Into<String>) -> Self {
        EvidenceLine { seen: seen.into(), measure: None }
    }

    pub(crate) fn measured(self, measure: impl Into<String>) -> Self {
        EvidenceLine { measure: Some(measure.into()), ..self }
    }

    pub(crate) fn lasting(self, seconds: u32) -> Self {
        self.measured(short_duration(seconds))
    }

    pub(crate) fn counted(self, count: u32) -> Self {
        self.measured(count.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_states_a_fact_and_may_carry_how_much_of_it() {
        let fact = EvidenceLine::stating("Not signed by any developer");
        assert_eq!(fact, EvidenceLine { seen: "Not signed by any developer".into(), measure: None });
        assert_eq!(fact.clone().measured("OpenAI").measure.as_deref(), Some("OpenAI"));
        assert_eq!(fact.clone().lasting(1690).measure.as_deref(), Some("28m 10s"));
        assert_eq!(fact.counted(3).measure.as_deref(), Some("3"));
    }

    #[test]
    fn a_line_with_no_measure_is_written_with_a_null() {
        let line = EvidenceLine::stating("Not signed by any developer");
        assert_eq!(serde_json::to_string(&line).unwrap(), r#"{"seen":"Not signed by any developer","measure":null}"#);
        assert!(serde_json::from_str::<EvidenceLine>(r#"{"seen": "x", "measure": null, "weight": 3}"#).is_err());
    }

    #[test]
    fn a_missing_field_is_refused_and_no_field_has_a_default() {
        assert!(serde_json::from_str::<EvidenceLine>(r#"{"seen": "x", "measure": null}"#).is_ok());
        assert!(serde_json::from_str::<EvidenceLine>(r#"{"seen": "x"}"#).unwrap_err().to_string().contains("measure"));
        assert!(serde_json::from_str::<EvidenceLine>(r#"{"measure": "3"}"#).unwrap_err().to_string().contains("seen"));
    }
}
