// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::BTreeMap;

use super::followed_app::FollowedApp;
use super::history::History;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Tie {
    StartedIt,
    StartedByIt,
}

pub(super) struct Relative<'a> {
    pub name: &'a str,
    pub tie: Tie,
    pub history: &'a History,
}

pub(super) fn relatives_of<'a>(app: &str, followed_apps: &'a BTreeMap<String, FollowedApp>) -> Vec<Relative<'a>> {
    let mut relatives: Vec<Relative<'a>> = Vec::new();
    let launcher = launcher_of(followed_apps.get(app)).filter(|launcher| *launcher != app);
    if let Some((name, followed)) = launcher.and_then(|launcher| followed_apps.get_key_value(launcher)) {
        relatives.push(Relative { name, tie: Tie::StartedIt, history: &followed.history });
    }
    for (name, followed) in followed_apps {
        let is_child = name != app && launcher_of(Some(followed)) == Some(app);
        if is_child {
            relatives.push(Relative { name, tie: Tie::StartedByIt, history: &followed.history });
        }
    }
    relatives
}

fn launcher_of(followed: Option<&FollowedApp>) -> Option<&str> {
    followed?.origin()?.launcher.as_deref()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::origin::Origin;

    fn started_by(launcher: &str) -> Origin {
        Origin { launcher: Some(launcher.to_string()), ..Origin::default() }
    }

    fn world() -> BTreeMap<String, FollowedApp> {
        [
            ("Overlay", Some(Origin::default())),
            ("engine", Some(started_by("Overlay"))),
            ("ears", Some(started_by("Overlay"))),
            ("orphan", Some(started_by("Gone"))),
            ("loop", Some(started_by("loop"))),
            ("Bystander", None),
        ]
        .map(|(name, origin)| (name.to_string(), FollowedApp::of_origin(origin)))
        .into()
    }

    fn names(relatives: &[Relative]) -> Vec<(String, Tie)> {
        relatives.iter().map(|relative| (relative.name.to_string(), relative.tie)).collect()
    }

    #[test]
    fn a_launcher_and_what_it_started_are_relatives_in_both_directions() {
        let followed_apps = world();
        assert_eq!(
            names(&relatives_of("Overlay", &followed_apps)),
            [("ears".to_string(), Tie::StartedByIt), ("engine".to_string(), Tie::StartedByIt)]
        );
        assert_eq!(names(&relatives_of("engine", &followed_apps)), [("Overlay".to_string(), Tie::StartedIt)]);
    }

    #[test]
    fn apps_started_by_the_same_launcher_are_not_relatives_of_each_other() {
        let followed_apps = world();
        assert!(!names(&relatives_of("engine", &followed_apps)).iter().any(|(name, _)| name == "ears"));
    }

    #[test]
    fn a_launcher_with_no_history_an_app_that_names_itself_and_a_stranger_have_no_relatives() {
        let followed_apps = world();
        assert_eq!(names(&relatives_of("orphan", &followed_apps)), []);
        assert_eq!(names(&relatives_of("loop", &followed_apps)), []);
        assert_eq!(names(&relatives_of("Bystander", &followed_apps)), []);
    }
}
