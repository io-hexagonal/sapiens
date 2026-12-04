// SPDX-License-Identifier: AGPL-3.0-only
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::duration_in_words::duration_in_words;
use crate::required_nullable::required_nullable;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", try_from = "EvidenceLineFields")]
pub struct EvidenceLine {
    pub seen: String,
    pub measure: Option<String>,
    pub services: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct EvidenceLineFields {
    seen: String,
    #[serde(deserialize_with = "required_nullable")]
    measure: Option<String>,
    services: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidEvidenceLine;

impl fmt::Display for InvalidEvidenceLine {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "an evidence line has a measure or names services, never both")
    }
}

impl TryFrom<EvidenceLineFields> for EvidenceLine {
    type Error = InvalidEvidenceLine;

    fn try_from(fields: EvidenceLineFields) -> Result<Self, Self::Error> {
        if fields.measure.is_some() && !fields.services.is_empty() {
            return Err(InvalidEvidenceLine);
        }
        Ok(EvidenceLine { seen: fields.seen, measure: fields.measure, services: fields.services })
    }
}

impl EvidenceLine {
    pub(crate) fn stating(seen: impl Into<String>) -> Self {
        EvidenceLine { seen: seen.into(), measure: None, services: Vec::new() }
    }

    pub(crate) fn measured(self, measure: impl Into<String>) -> Self {
        EvidenceLine { measure: Some(measure.into()), services: Vec::new(), ..self }
    }

    pub(crate) fn lasting(self, seconds: u32) -> Self {
        self.measured(duration_in_words(seconds))
    }

    pub(crate) fn counted(self, count: u32) -> Self {
        self.measured(count.to_string())
    }

    pub(crate) fn naming_services(self, services: Vec<String>) -> Self {
        EvidenceLine { measure: None, services, ..self }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_states_a_fact_and_may_carry_how_much_of_it() {
        let fact = EvidenceLine::stating("Not signed by any developer");
        assert_eq!(fact, EvidenceLine { seen: "Not signed by any developer".into(), measure: None, services: vec![] });
        assert_eq!(fact.clone().measured("3 in the last minute").measure.as_deref(), Some("3 in the last minute"));
        assert_eq!(fact.clone().lasting(1690).measure.as_deref(), Some("28m 10s"));
        assert_eq!(fact.counted(3).measure.as_deref(), Some("3"));
    }

    #[test]
    fn a_line_about_services_names_them_in_place_of_a_measure() {
        let line = EvidenceLine::stating("Contacted listed AI services").naming_services(vec!["OpenAI".into()]);
        assert_eq!(line.measure, None);
        assert_eq!(line.services, ["OpenAI"]);
        assert_eq!(
            serde_json::to_string(&line).unwrap(),
            r#"{"seen":"Contacted listed AI services","measure":null,"services":["OpenAI"]}"#
        );
    }

    #[test]
    fn a_line_with_no_measure_is_written_with_a_null_and_no_services() {
        let line = EvidenceLine::stating("Not signed by any developer");
        assert_eq!(
            serde_json::to_string(&line).unwrap(),
            r#"{"seen":"Not signed by any developer","measure":null,"services":[]}"#
        );
        assert!(serde_json::from_str::<EvidenceLine>(r#"{"seen": "x", "measure": null, "services": [], "weight": 3}"#)
            .is_err());
    }

    #[test]
    fn a_line_with_both_a_measure_and_services_is_refused() {
        let refusal =
            serde_json::from_str::<EvidenceLine>(r#"{"seen": "x", "measure": "OpenAI", "services": ["OpenAI"]}"#)
                .unwrap_err();
        assert!(refusal.to_string().contains("never both"), "{refusal}");
    }

    #[test]
    fn a_missing_field_is_refused_and_no_field_has_a_default() {
        assert!(serde_json::from_str::<EvidenceLine>(r#"{"seen": "x", "measure": null, "services": []}"#).is_ok());
        let without_measure = serde_json::from_str::<EvidenceLine>(r#"{"seen": "x", "services": []}"#);
        assert!(without_measure.unwrap_err().to_string().contains("measure"));
        let without_services = serde_json::from_str::<EvidenceLine>(r#"{"seen": "x", "measure": null}"#);
        assert!(without_services.unwrap_err().to_string().contains("services"));
        let without_seen = serde_json::from_str::<EvidenceLine>(r#"{"measure": "3", "services": []}"#);
        assert!(without_seen.unwrap_err().to_string().contains("seen"));
    }
}
