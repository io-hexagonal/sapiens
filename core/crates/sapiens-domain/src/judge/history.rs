// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::BTreeMap;

use crate::evidence::Usage;
use crate::listed_ai_tools::{
    is_known_assistant, is_local_model_runtime, service_for_destination, service_of_ai_tool_named, Service,
};

use super::sample::Sample;
use super::standing::Standing;

const SECONDS_IN_A_MINUTE: usize = 60;
pub(super) const HISTORY_SECONDS: usize = 120;
const MOST_DESTINATIONS_SHOWN: usize = 4;
const TOGETHER_WITHIN_SECONDS: u64 = 300;

#[derive(Debug, Default)]
pub(super) struct History {
    pub samples: Vec<Sample>,
    pub destinations_shown: Vec<String>,
    pub ai_services: Vec<Service>,
    pub seconds_by_usage: BTreeMap<Usage, u32>,
    pub standing: Option<Standing>,
    pub is_named_assistant: bool,
    pub is_named_local_runtime: bool,
    pub service_of_the_ai_tool_it_is_named_as: Option<&'static str>,

    pub seconds_hidden_from_capture_on_screen: u32,
    pub seconds_hidden_from_capture_off_screen: u32,
    pub shown_seconds: u32,
    pub microphone_seconds: u32,
    pub reacting_seconds: u32,
    pub hidden_while_following_seconds: u32,
    pub unseen_ai_seconds: u32,
    pub bare_address_connections: u32,
    pub ai_connections: u32,
    pub has_hidden_around_ai_contact: bool,
    pub last_hidden_at_second: Option<u64>,
    last_ai_contact_at_second: Option<u64>,
}

impl History {
    pub fn of(app: &str) -> History {
        History {
            is_named_assistant: is_known_assistant(app),
            is_named_local_runtime: is_local_model_runtime(app),
            service_of_the_ai_tool_it_is_named_as: service_of_ai_tool_named(app),
            ..History::default()
        }
    }

    pub fn hides_from_capture(&self) -> bool {
        self.seconds_hidden_from_capture_on_screen > 0 || self.seconds_hidden_from_capture_off_screen > 0
    }

    pub fn bears_on_ai(&self) -> bool {
        self.is_named_assistant
            || self.is_named_local_runtime
            || self.service_of_the_ai_tool_it_is_named_as.is_some()
            || !self.ai_services.is_empty()
            || self.hides_from_capture()
            || self.microphone_seconds > 0
            || self.reacting_seconds > 0
    }

    pub fn seconds_not_idle(&self) -> u32 {
        self.seconds_by_usage.iter().filter(|(usage, _)| **usage != Usage::Idle).map(|(_, seconds)| *seconds).sum()
    }

    pub fn the_last_minute(&self) -> &[Sample] {
        &self.samples[self.samples.len().saturating_sub(SECONDS_IN_A_MINUTE)..]
    }

    pub fn is_forgettable(&self) -> bool {
        self.samples.len() >= HISTORY_SECONDS
            && !self.bears_on_ai()
            && !self.samples.iter().any(Sample::shows_any_activity)
    }

    pub fn push(&mut self, sample: Sample, second: u64) {
        let was_near =
            |earlier: Option<u64>| earlier.is_some_and(|at| second.saturating_sub(at) <= TOGETHER_WITHIN_SECONDS);
        if sample.ai_connections > 0 {
            self.has_hidden_around_ai_contact |= was_near(self.last_hidden_at_second);
            self.last_ai_contact_at_second = Some(second);
            self.unseen_ai_seconds += u32::from(sample.shown_windows == 0);
        }
        if sample.on_screen_windows_hidden_from_capture > 0 {
            self.has_hidden_around_ai_contact |= was_near(self.last_ai_contact_at_second);
            self.last_hidden_at_second = Some(second);
            self.seconds_hidden_from_capture_on_screen += 1;
        }
        self.seconds_hidden_from_capture_off_screen += u32::from(sample.off_screen_windows_hidden_from_capture > 0);
        self.shown_seconds += u32::from(sample.shown_windows > 0);
        self.microphone_seconds += u32::from(sample.is_using_microphone);
        self.bare_address_connections = self.bare_address_connections.saturating_add(sample.bare_address_connections);
        self.ai_connections = self.ai_connections.saturating_add(sample.ai_connections);
        self.samples.push(sample);
        keep_newest(&mut self.samples, HISTORY_SECONDS);
    }

    pub fn remember_destinations(&mut self, destinations: &[String]) {
        for destination in destinations {
            if !self.destinations_shown.contains(destination) {
                self.destinations_shown.push(destination.clone());
            }
            if let Some(service) =
                service_for_destination(destination).filter(|service| !self.ai_services.contains(service))
            {
                self.ai_services.push(service);
            }
        }
        keep_newest(&mut self.destinations_shown, MOST_DESTINATIONS_SHOWN);
    }

    pub fn settle(&mut self, standing: Standing, reacts_to_input: bool) {
        let last = self.samples.last();
        let is_hiding = last.is_some_and(|sample| sample.on_screen_windows_hidden_from_capture > 0);
        let is_following = reacts_to_input || last.is_some_and(|sample| sample.is_using_microphone);
        self.hidden_while_following_seconds += u32::from(is_hiding && is_following);
        self.reacting_seconds += u32::from(reacts_to_input);
        *self.seconds_by_usage.entry(standing.usage).or_default() += 1;
        self.standing = Some(standing);
    }
}

pub(super) fn keep_newest<T>(items: &mut Vec<T>, length: usize) {
    let excess = items.len().saturating_sub(length);
    items.drain(..excess);
}

#[cfg(test)]
mod tests {
    use super::super::examples::{hiding, idle};
    use super::*;

    const THE_PAGE_THAT_EXPLAINS_FINDINGS: &str = include_str!("../../../../../docs/how-it-works.md");

    #[test]
    fn the_page_that_explains_findings_states_how_long_history_is_kept_and_what_together_means() {
        let statements = [
            format!("| History kept second by second | {HISTORY_SECONDS} seconds |"),
            format!(
                "| Hiding and AI use are \"together\" within | {} minutes.",
                TOGETHER_WITHIN_SECONDS / SECONDS_IN_A_MINUTE as u64
            ),
            format!("\"Together\" is within {TOGETHER_WITHIN_SECONDS} seconds"),
        ];
        for statement in statements {
            assert!(THE_PAGE_THAT_EXPLAINS_FINDINGS.contains(&statement), "{statement}");
        }
    }

    fn contacting_ai() -> Sample {
        Sample { connections: 1, ai_connections: 1, ..Sample::default() }
    }

    #[test]
    fn keeps_the_newest_items() {
        let mut items = vec![1, 2, 3, 4, 5];
        keep_newest(&mut items, 3);
        assert_eq!(items, [3, 4, 5]);
        keep_newest(&mut items, 10);
        assert_eq!(items, [3, 4, 5]);
    }

    #[test]
    fn a_full_history_drops_its_oldest_second() {
        let mut history = History::default();
        for second in 0..HISTORY_SECONDS + 5 {
            history.push(Sample { keys: u32::try_from(second).unwrap(), ..Sample::default() }, 0);
        }
        assert_eq!(history.samples.len(), HISTORY_SECONDS);
        assert_eq!(history.samples[0].keys, 5);
        assert_eq!(history.the_last_minute().len(), SECONDS_IN_A_MINUTE);
        assert_eq!(history.the_last_minute()[0].keys, 65);
    }

    #[test]
    fn each_kind_of_second_is_counted_once() {
        let mut history = History::default();
        history.push(
            Sample { on_screen_windows_hidden_from_capture: 3, is_using_microphone: true, ..Sample::default() },
            0,
        );
        history.push(
            Sample {
                off_screen_windows_hidden_from_capture: 2,
                shown_windows: 4,
                bare_address_connections: 6,
                ..Sample::default()
            },
            1,
        );
        history.push(Sample::default(), 2);
        assert_eq!(history.seconds_hidden_from_capture_on_screen, 1);
        assert_eq!(history.seconds_hidden_from_capture_off_screen, 1);
        assert_eq!(history.shown_seconds, 1);
        assert_eq!(history.microphone_seconds, 1);
        assert_eq!(history.bare_address_connections, 6);
        assert_eq!(history.last_hidden_at_second, Some(0));
        assert!(history.hides_from_capture());
        assert!(!History::default().hides_from_capture());
    }

    #[test]
    fn counts_from_the_host_cannot_overflow() {
        let mut history = History::default();
        history.push(Sample { bare_address_connections: u32::MAX, ..Sample::default() }, 0);
        history.push(Sample { bare_address_connections: u32::MAX, ..Sample::default() }, 1);
        assert_eq!(history.bare_address_connections, u32::MAX);
    }

    #[test]
    fn ai_contact_with_nothing_shown_is_counted_as_unseen() {
        let mut history = History::default();
        history.push(contacting_ai(), 0);
        history.push(Sample { shown_windows: 1, ..contacting_ai() }, 1);
        history.push(Sample::default(), 2);
        assert_eq!(history.unseen_ai_seconds, 1);
    }

    #[test]
    fn hiding_and_ai_contact_go_together_only_when_close_in_time_in_either_order() {
        let mut ai_first = History::default();
        ai_first.push(contacting_ai(), 0);
        ai_first.push(hiding(), TOGETHER_WITHIN_SECONDS);
        assert!(ai_first.has_hidden_around_ai_contact);

        let mut hiding_first = History::default();
        hiding_first.push(hiding(), 0);
        hiding_first.push(contacting_ai(), TOGETHER_WITHIN_SECONDS);
        assert!(hiding_first.has_hidden_around_ai_contact);

        let mut far_apart = History::default();
        far_apart.push(contacting_ai(), 0);
        far_apart.push(hiding(), TOGETHER_WITHIN_SECONDS + 1);
        far_apart.push(Sample::default(), TOGETHER_WITHIN_SECONDS * 2 + 2);
        far_apart.push(contacting_ai(), TOGETHER_WITHIN_SECONDS * 2 + 3);
        assert!(!far_apart.has_hidden_around_ai_contact);

        let mut same_second = History::default();
        same_second.push(Sample { on_screen_windows_hidden_from_capture: 1, ..contacting_ai() }, 7);
        assert!(same_second.has_hidden_around_ai_contact);
    }

    #[test]
    fn destinations_are_remembered_once_and_services_for_the_whole_session() {
        let mut history = History::default();
        let destinations: Vec<String> =
            ["api.openai.com", "a.example", "b.example", "c.example", "d.example", "a.example"]
                .map(String::from)
                .into();
        history.remember_destinations(&destinations);
        assert_eq!(
            history.destinations_shown,
            ["a.example", "b.example", "c.example", "d.example"],
            "the newest four, each once"
        );
        assert_eq!(history.ai_services.len(), 1, "the service outlives the list of recent destinations");
        history.remember_destinations(&destinations);
        assert_eq!(history.ai_services.len(), 1, "and is remembered once however often it is contacted");
    }

    #[test]
    fn settling_counts_the_usage_the_reaction_and_hiding_while_following() {
        let mut history = History::default();
        history.push(
            Sample { on_screen_windows_hidden_from_capture: 1, is_using_microphone: true, ..Sample::default() },
            0,
        );
        history.settle(idle(), false);
        history.push(hiding(), 1);
        history.settle(idle(), true);
        history.push(hiding(), 2);
        history.settle(idle(), false);
        history.push(Sample { is_using_microphone: true, ..Sample::default() }, 3);
        history.settle(idle(), true);
        assert_eq!(history.hidden_while_following_seconds, 2, "hiding while listening, then hiding while reacting");
        assert_eq!(history.reacting_seconds, 2);
        assert_eq!(history.seconds_by_usage[&Usage::Idle], 4);
    }

    #[test]
    fn a_name_on_the_lists_is_noticed_when_the_history_is_created() {
        assert!(History::of("Cluely").is_named_assistant);
        assert!(History::of("ollama").is_named_local_runtime);
        let ordinary = History::of("Notes");
        assert!(!ordinary.is_named_assistant && !ordinary.is_named_local_runtime && !ordinary.bears_on_ai());
    }

    #[test]
    fn anything_that_bears_on_the_ai_finding_is_kept_for_the_session() {
        let quiet = |mut history: History| {
            for second in 0..HISTORY_SECONDS as u64 * 2 {
                history.push(Sample::default(), second + 1);
            }
            history
        };
        let with = |sample: Sample| {
            let mut history = History::default();
            history.push(sample, 0);
            history
        };
        assert!(quiet(History::default()).is_forgettable());
        assert!(!quiet(with(hiding())).is_forgettable());
        assert!(
            !quiet(with(Sample { off_screen_windows_hidden_from_capture: 1, ..Sample::default() })).is_forgettable()
        );
        assert!(!quiet(with(Sample { is_using_microphone: true, ..Sample::default() })).is_forgettable());
        assert!(!quiet(History::of("Cluely")).is_forgettable());
        assert!(!quiet(History::of("ollama")).is_forgettable());

        let mut contacted = History::default();
        contacted.remember_destinations(&["claude.ai".to_string()]);
        assert!(!quiet(contacted).is_forgettable());

        let mut reacted = History::default();
        reacted.push(Sample::default(), 0);
        reacted.settle(idle(), true);
        assert!(!quiet(reacted).is_forgettable());
    }

    #[test]
    fn nothing_is_forgotten_before_a_full_history_or_while_it_still_shows_something() {
        let mut history = History::default();
        for second in 0..HISTORY_SECONDS as u64 - 1 {
            history.push(Sample::default(), second);
        }
        assert!(!history.is_forgettable(), "not yet a full history");
        history.push(Sample { usable_windows: 1, ..Sample::default() }, 500);
        assert!(!history.is_forgettable(), "a window is still within the history");
    }
}
