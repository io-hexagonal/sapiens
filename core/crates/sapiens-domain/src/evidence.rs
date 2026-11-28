// SPDX-License-Identifier: AGPL-3.0-only

//! What the judge hands back.

use serde::{Deserialize, Serialize};

/// How an app is being used, judged from its surfaces over the last minute.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Assessment {
    ActiveUse,
    PassiveUse,
    Background,
    Idle,
}

impl Assessment {
    pub fn label(self) -> &'static str {
        match self {
            Assessment::ActiveUse => "In active use",
            Assessment::PassiveUse => "In passive use",
            Assessment::Background => "Background activity",
            Assessment::Idle => "Idle",
        }
    }
}

/// One surface of one app.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceLeaf {
    pub name: String,
    pub active: bool,
    pub detail: String,
}

/// How strongly the evidence points at AI tooling. Declared from most to least serious.
///
/// None of these is proof. Each comes with the evidence it rests on, and the evidence is
/// what a person should read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Level {
    /// Uses AI, and for a sustained time had windows on screen that screen capture cannot see.
    HiddenAssistant,
    /// Something short of that which still deserves a look: AI with windows kept out of
    /// sight, AI from a program that never showed a window, or hiding and following along
    /// in a program of unusual origin.
    Suspected,
    /// Uses AI services in the open.
    AiUse,
}

impl Level {
    pub fn label(self) -> &'static str {
        match self {
            Level::HiddenAssistant => "Likely hidden AI assistant",
            Level::Suspected => "Worth a closer look",
            Level::AiUse => "Uses AI services",
        }
    }
}

/// What the evidence says about AI tooling in one app.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiFinding {
    pub level: Level,
    pub label: String,
    /// The dots that were connected, one per line.
    pub evidence: Vec<String>,
}

impl AiFinding {
    pub(crate) fn new(level: Level, evidence: Vec<String>) -> Self {
        AiFinding { level, label: level.label().to_string(), evidence }
    }
}

/// Seconds an app spent in one assessment since it was first seen this session. An app
/// that stays completely quiet for two minutes and shows nothing worth keeping is forgotten,
/// and counted afresh if it comes back.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TotalSeconds {
    pub assessment: Assessment,
    pub label: String,
    pub seconds: u32,
}

/// One app with its leaves and the combined verdict.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppEvidence {
    pub name: String,
    /// Packaged as an app, as opposed to a bare program.
    pub is_bundled_app: bool,
    pub assessment: Assessment,
    pub assessment_label: String,
    pub reason: String,
    /// Things worth a second look from a privacy point of view.
    pub flags: Vec<String>,
    /// The AI verdict, when there is any evidence of AI tooling.
    pub ai: Option<AiFinding>,
    pub leaves: Vec<EvidenceLeaf>,
    pub totals: Vec<TotalSeconds>,
    /// Has a window, focus or audio: worth showing even when background programs are hidden.
    pub is_user_facing: bool,
}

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

/// Everything the judge has to say after one second.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Report {
    /// Every app, most actively used first.
    pub apps: Vec<AppEvidence>,
    /// What this machine or this session keeps out of view.
    pub notes: Vec<String>,
    /// Apps the judge needs to know the origin of. While this list is not empty, no AI
    /// verdict is given for any app: one app's origin can change how another is judged, so
    /// nothing is guessed. Supply their provenance and ask again.
    pub wants_origin: Vec<String>,
}

/// "1h 05m", "12m 30s" or "8s".
pub fn short_duration(seconds: u32) -> String {
    let (hours, minutes, rest) = (seconds / 3600, (seconds % 3600) / 60, seconds % 60);
    if hours > 0 {
        format!("{hours}h {minutes:02}m")
    } else if minutes > 0 {
        format!("{minutes}m {rest:02}s")
    } else {
        format!("{rest}s")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_durations_at_each_scale() {
        assert_eq!(short_duration(0), "0s");
        assert_eq!(short_duration(8), "8s");
        assert_eq!(short_duration(750), "12m 30s");
        assert_eq!(short_duration(65), "1m 05s");
        assert_eq!(short_duration(3900), "1h 05m");
    }

    #[test]
    fn an_unknown_origin_is_not_out_of_the_ordinary() {
        assert!(!Provenance::default().is_out_of_the_ordinary());
        assert!(!Provenance { signature: Signature::Developer, ..Provenance::default() }.is_out_of_the_ordinary());
        assert!(Provenance { signature: Signature::Unsigned, ..Provenance::default() }.is_out_of_the_ordinary());
        assert!(Provenance { signature: Signature::SelfSigned, ..Provenance::default() }.is_out_of_the_ordinary());
        assert!(Provenance { is_in_unusual_place: true, ..Provenance::default() }.is_out_of_the_ordinary());
    }

    #[test]
    fn labels_say_what_each_value_means() {
        assert_eq!(Assessment::ActiveUse.label(), "In active use");
        assert_eq!(Assessment::PassiveUse.label(), "In passive use");
        assert_eq!(Assessment::Background.label(), "Background activity");
        assert_eq!(Assessment::Idle.label(), "Idle");
        assert_eq!(Level::HiddenAssistant.label(), "Likely hidden AI assistant");
        assert_eq!(Level::Suspected.label(), "Worth a closer look");
        assert_eq!(Level::AiUse.label(), "Uses AI services");
    }

    #[test]
    fn levels_order_from_most_to_least_serious() {
        assert!(Level::HiddenAssistant < Level::Suspected);
        assert!(Level::Suspected < Level::AiUse);
    }

    #[test]
    fn the_wire_names_are_camel_case() {
        assert_eq!(serde_json::to_string(&Level::AiUse).unwrap(), "\"aiUse\"");
        assert_eq!(serde_json::to_string(&Assessment::ActiveUse).unwrap(), "\"activeUse\"");
        let origin: Provenance = serde_json::from_str(r#"{"signature": "selfSigned"}"#).unwrap();
        assert_eq!(origin.signature, Signature::SelfSigned);
        assert_eq!(origin.launcher, None);
    }
}
