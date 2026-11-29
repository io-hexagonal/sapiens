// SPDX-License-Identifier: AGPL-3.0-only
use crate::origin::Origin;

use super::history::History;

#[derive(Debug, Default)]
pub(super) struct FollowedApp {
    pub history: History,
    origin: Option<Origin>,
    is_part_of_the_operating_system: Option<bool>,
}

impl FollowedApp {
    pub fn named(app: &str) -> Self {
        FollowedApp { history: History::of(app), ..Self::default() }
    }

    #[cfg(test)]
    pub fn of_origin(origin: Option<Origin>) -> Self {
        FollowedApp { origin, ..Self::default() }
    }

    pub fn learn(&mut self, origin: Origin) {
        let has_been_part_so_far = self.is_part_of_the_operating_system.unwrap_or(true);
        self.is_part_of_the_operating_system = Some(has_been_part_so_far && origin.is_part_of_the_operating_system);
        if self.history.bears_on_ai() {
            self.origin = Some(origin);
        }
    }

    pub fn origin(&self) -> Option<&Origin> {
        self.origin.as_ref()
    }

    pub fn is_its_origin_wanted(&self) -> bool {
        self.is_part_of_the_operating_system.is_none() || (self.history.bears_on_ai() && self.origin.is_none())
    }

    pub fn is_part_of_the_operating_system(&self) -> bool {
        self.is_part_of_the_operating_system.unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::judge::sample::Sample;

    fn part_of_the_operating_system(is_part: bool) -> Origin {
        Origin { is_part_of_the_operating_system: is_part, ..Origin::default() }
    }

    fn app_that_used_the_microphone() -> FollowedApp {
        let mut followed = FollowedApp::named("Notes");
        followed.history.push(Sample { is_using_microphone: true, ..Sample::default() }, 1);
        followed
    }

    #[test]
    fn the_origin_of_an_app_is_wanted_until_it_is_learnt_once() {
        let mut followed = FollowedApp::named("Notes");
        assert!(followed.is_its_origin_wanted());
        followed.learn(Origin::default());
        assert!(!followed.is_its_origin_wanted());
    }

    #[test]
    fn the_origin_is_kept_only_for_an_app_that_bears_on_the_ai_finding_and_is_wanted_again_once_it_does() {
        let mut followed = FollowedApp::named("Notes");
        followed.learn(Origin::default());
        assert_eq!(followed.origin(), None);
        followed.history.push(Sample { is_using_microphone: true, ..Sample::default() }, 1);
        assert!(followed.is_its_origin_wanted());
        followed.learn(Origin::default());
        assert_eq!(followed.origin(), Some(&Origin::default()));
        assert!(!followed.is_its_origin_wanted());
    }

    #[test]
    fn an_app_is_part_of_the_operating_system_only_while_every_origin_learnt_says_so() {
        let mut followed = app_that_used_the_microphone();
        assert!(!followed.is_part_of_the_operating_system());
        followed.learn(part_of_the_operating_system(true));
        assert!(followed.is_part_of_the_operating_system());
        followed.learn(part_of_the_operating_system(false));
        followed.learn(part_of_the_operating_system(true));
        assert!(!followed.is_part_of_the_operating_system());
    }
}
