// SPDX-License-Identifier: AGPL-3.0-only
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Signature {
    #[default]
    Unknown,
    Unsigned,
    SelfSigned,
    Developer,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct Provenance {
    pub location: String,
    pub signature: Signature,
    pub is_in_unusual_place: bool,
    pub launcher: Option<String>,
    pub has_name_twin: bool,
}

impl Provenance {
    pub(crate) fn is_out_of_the_ordinary(&self) -> bool {
        matches!(self.signature, Signature::Unsigned | Signature::SelfSigned) || self.is_in_unusual_place
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_origin_is_not_out_of_the_ordinary() {
        assert!(!Provenance::default().is_out_of_the_ordinary());
        assert!(!Provenance { signature: Signature::Developer, ..Provenance::default() }.is_out_of_the_ordinary());
        assert!(Provenance { signature: Signature::Unsigned, ..Provenance::default() }.is_out_of_the_ordinary());
        assert!(Provenance { signature: Signature::SelfSigned, ..Provenance::default() }.is_out_of_the_ordinary());
        assert!(Provenance { is_in_unusual_place: true, ..Provenance::default() }.is_out_of_the_ordinary());
    }

    #[test]
    fn the_wire_names_are_camel_case_and_what_is_left_out_is_not_known() {
        let origin: Provenance = serde_json::from_str(r#"{"signature": "selfSigned"}"#).unwrap();
        assert_eq!(origin.signature, Signature::SelfSigned);
        assert_eq!(origin.launcher, None);
    }
}
