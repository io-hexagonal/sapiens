// SPDX-License-Identifier: AGPL-3.0-only
use serde::{Deserialize, Serialize};

/// Who vouches for a program.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Signature {
    /// Could not be read, for instance because the program has quit. Says nothing either way.
    #[default]
    Unknown,
    /// Not signed at all.
    Unsigned,
    /// Signed without a developer identity: anyone can do this on their own machine.
    SelfSigned,
    /// Signed by an identified developer, or by the system's maker.
    Developer,
}

/// Where an app comes from: who signed it, where it runs from and what started it.
/// A name is only a label the program chose for itself; these are harder to choose.
/// Each system fills this in its own way (code signature on macOS, Authenticode on Windows).
/// Everything defaults to "not known", which is never held against an app.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct Provenance {
    /// The app's location, shortened for display.
    pub location: String,
    pub signature: Signature,
    /// Outside the folders where apps are normally installed.
    pub is_in_unusual_place: bool,
    /// The app that started it, when that is known and is a different app.
    pub launcher: Option<String>,
    /// Another app with the same name runs from a different place.
    pub has_name_twin: bool,
}

impl Provenance {
    /// Not what an installed, developer-signed app looks like.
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
