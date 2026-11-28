// SPDX-License-Identifier: AGPL-3.0-only

//! Which apps belong together?
//!
//! The parts of a tool can be split across programs: one shows a window, another does the
//! work. When one app started another, the two are treated as relatives and judged in the
//! light of each other.
//!
//! Being signed by the same developer is deliberately not a tie. Large vendors sign many
//! unrelated apps, and treating those as one tool accuses the wrong program.

use std::collections::BTreeMap;

use crate::provenance::Provenance;

use super::history::History;

/// How a relative is tied to the app being judged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Tie {
    /// The relative started the app.
    StartedIt,
    /// The app started the relative.
    StartedByIt,
}

/// Another app tied to the one being judged, with its record for the session.
pub(super) struct Relative<'a> {
    pub name: &'a str,
    pub tie: Tie,
    pub seen: &'a History,
}

/// The apps that started `app` or were started by it, among those with a history this session.
pub(super) fn relatives_of<'a>(
    app: &str,
    origins: &'a BTreeMap<String, Provenance>,
    history: &'a BTreeMap<String, History>,
) -> Vec<Relative<'a>> {
    let mut relatives: Vec<Relative<'a>> = Vec::new();
    let launcher = origins.get(app).and_then(|origin| origin.launcher.as_deref()).filter(|launcher| *launcher != app);
    if let Some((name, seen)) = launcher.and_then(|launcher| history.get_key_value(launcher)) {
        relatives.push(Relative { name, tie: Tie::StartedIt, seen });
    }
    for (name, origin) in origins {
        let is_child = name != app && origin.launcher.as_deref() == Some(app);
        if let Some(seen) = history.get(name).filter(|_| is_child) {
            relatives.push(Relative { name, tie: Tie::StartedByIt, seen });
        }
    }
    relatives
}

#[cfg(test)]
mod tests {
    use super::*;

    fn started_by(launcher: &str) -> Provenance {
        Provenance { launcher: Some(launcher.to_string()), ..Provenance::default() }
    }

    fn world() -> (BTreeMap<String, Provenance>, BTreeMap<String, History>) {
        let origins = BTreeMap::from([
            ("Overlay".to_string(), Provenance::default()),
            ("engine".to_string(), started_by("Overlay")),
            ("ears".to_string(), started_by("Overlay")),
            ("orphan".to_string(), started_by("Gone")),
            ("loop".to_string(), started_by("loop")),
        ]);
        let history = ["Overlay", "engine", "ears", "orphan", "loop", "Bystander"]
            .map(|name| (name.to_string(), History::default()))
            .into();
        (origins, history)
    }

    fn names(relatives: &[Relative]) -> Vec<(String, Tie)> {
        relatives.iter().map(|relative| (relative.name.to_string(), relative.tie)).collect()
    }

    #[test]
    fn a_launcher_and_what_it_started_are_relatives_in_both_directions() {
        let (origins, history) = world();
        assert_eq!(
            names(&relatives_of("Overlay", &origins, &history)),
            [("ears".to_string(), Tie::StartedByIt), ("engine".to_string(), Tie::StartedByIt)]
        );
        assert_eq!(names(&relatives_of("engine", &origins, &history)), [("Overlay".to_string(), Tie::StartedIt)]);
    }

    #[test]
    fn apps_started_by_the_same_launcher_are_not_relatives_of_each_other() {
        let (origins, history) = world();
        assert!(!names(&relatives_of("engine", &origins, &history)).iter().any(|(name, _)| name == "ears"));
    }

    #[test]
    fn a_launcher_with_no_history_an_app_that_names_itself_and_a_stranger_have_no_relatives() {
        let (origins, history) = world();
        assert_eq!(names(&relatives_of("orphan", &origins, &history)), []);
        assert_eq!(names(&relatives_of("loop", &origins, &history)), []);
        assert_eq!(names(&relatives_of("Bystander", &origins, &history)), []);
    }
}
