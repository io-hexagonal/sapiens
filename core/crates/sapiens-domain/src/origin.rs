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
pub struct Origin {
    pub location: String,
    pub signature: Signature,
    pub is_in_unusual_place: bool,
    pub launcher: Option<String>,
    pub has_name_twin: bool,
    pub is_part_of_the_operating_system: bool,
}

impl Origin {
    pub(crate) fn is_out_of_the_ordinary(&self) -> bool {
        matches!(self.signature, Signature::Unsigned | Signature::SelfSigned) || self.is_in_unusual_place
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_origin_is_not_out_of_the_ordinary() {
        assert!(!Origin::default().is_out_of_the_ordinary());
        assert!(!Origin { signature: Signature::Developer, ..Origin::default() }.is_out_of_the_ordinary());
        assert!(Origin { signature: Signature::Unsigned, ..Origin::default() }.is_out_of_the_ordinary());
        assert!(Origin { signature: Signature::SelfSigned, ..Origin::default() }.is_out_of_the_ordinary());
        assert!(Origin { is_in_unusual_place: true, ..Origin::default() }.is_out_of_the_ordinary());
    }

    #[test]
    fn the_wire_names_are_camel_case_and_what_is_left_out_is_not_known() {
        let origin: Origin = serde_json::from_str(r#"{"signature": "selfSigned"}"#).unwrap();
        assert_eq!(origin.signature, Signature::SelfSigned);
        assert_eq!(origin.launcher, None);
        assert!(!origin.is_part_of_the_operating_system);
        let part: Origin = serde_json::from_str(r#"{"isPartOfTheOperatingSystem": true}"#).unwrap();
        assert!(part.is_part_of_the_operating_system);
    }
}
