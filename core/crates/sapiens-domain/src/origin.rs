// SPDX-License-Identifier: AGPL-3.0-only
use serde::{Deserialize, Serialize};

use crate::icon::Icon;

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
    pub icon: Option<Icon>,
}

impl Origin {
    pub(crate) fn is_out_of_the_ordinary(&self) -> bool {
        matches!(self.signature, Signature::Unsigned | Signature::SelfSigned) || self.is_in_unusual_place
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::small_image::examples::PNG_OF_ONE_PIXEL;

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
        assert_eq!(origin.icon, None);
        let part: Origin = serde_json::from_str(r#"{"isPartOfTheOperatingSystem": true}"#).unwrap();
        assert!(part.is_part_of_the_operating_system);
    }

    #[test]
    fn an_icon_is_read_when_it_is_a_small_png_and_refused_otherwise() {
        let png = format!("data:image/png;base64,{PNG_OF_ONE_PIXEL}");
        let with_an_icon: Origin = serde_json::from_str(&format!(r#"{{"icon": "{png}"}}"#)).unwrap();
        assert_eq!(with_an_icon.icon.map(String::from), Some(png));
        let with_none: Origin = serde_json::from_str(r#"{"icon": null}"#).unwrap();
        assert_eq!(with_none.icon, None);
        assert!(serde_json::from_str::<Origin>(r#"{"icon": "https://example.org/icon.png"}"#).is_err());
    }
}
