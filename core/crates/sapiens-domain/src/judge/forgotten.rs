// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::BTreeMap;

use crate::evidence::Usage;

use super::add_seconds;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ForgottenApp {
    pub seconds_by_usage: BTreeMap<Usage, u32>,
    pub is_part_of_the_operating_system: bool,
}

impl ForgottenApp {
    pub fn keep(
        forgotten: &mut BTreeMap<String, ForgottenApp>,
        app: String,
        seconds_by_usage: &BTreeMap<Usage, u32>,
        is_part_of_the_operating_system: bool,
    ) {
        let kept = forgotten.entry(app).or_insert_with(|| ForgottenApp {
            seconds_by_usage: BTreeMap::new(),
            is_part_of_the_operating_system: true,
        });
        add_seconds(&mut kept.seconds_by_usage, seconds_by_usage);
        kept.is_part_of_the_operating_system &= is_part_of_the_operating_system;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_app_forgotten_twice_keeps_all_its_seconds_and_is_a_part_of_the_operating_system_only_if_it_was_both_times() {
        let mut forgotten = BTreeMap::new();
        ForgottenApp::keep(&mut forgotten, "agent".to_string(), &BTreeMap::from([(Usage::Background, 3)]), true);
        assert_eq!(
            forgotten["agent"],
            ForgottenApp {
                seconds_by_usage: BTreeMap::from([(Usage::Background, 3)]),
                is_part_of_the_operating_system: true
            }
        );
        ForgottenApp::keep(&mut forgotten, "agent".to_string(), &BTreeMap::from([(Usage::Background, 2)]), false);
        assert_eq!(
            forgotten["agent"],
            ForgottenApp {
                seconds_by_usage: BTreeMap::from([(Usage::Background, 5)]),
                is_part_of_the_operating_system: false
            }
        );
    }
}
