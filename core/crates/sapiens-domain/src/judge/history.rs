// SPDX-License-Identifier: AGPL-3.0-only

//! What each app has done all session.

use std::collections::BTreeMap;

use crate::evidence::Assessment;
use crate::signatures::{is_known_assistant, is_local_model_runtime, service_for_host, Service};

use super::sample::Sample;
use super::standing::Standing;

/// Verdicts about use look at this many seconds.
const WINDOW: usize = 60;
/// The "reacts to your input" check looks at this many seconds, so this much is kept.
pub(super) const HISTORY_LENGTH: usize = 120;
/// How many recent destinations are kept for display.
const DESTINATIONS_SHOWN: usize = 4;
/// Hiding and contacting AI count as happening together when they are this close in time.
/// Connections are only seen when they open, so a tool in steady use shows up as an
/// occasional new connection rather than a continuous one.
const TOGETHER_WITHIN: u64 = 300;

/// One app's record for the session.
#[derive(Debug, Default)]
pub(super) struct History {
    /// The last [`HISTORY_LENGTH`] seconds, oldest first.
    pub samples: Vec<Sample>,
    /// The most recent destinations, for display.
    pub hosts: Vec<String>,
    /// The AI services contacted since the session began.
    pub ai_services: Vec<Service>,
    /// Seconds spent in each assessment since the app was first seen.
    pub totals: BTreeMap<Assessment, u32>,
    /// How the app stands as of the latest second.
    pub standing: Option<Standing>,
    /// Packaged as an app. Once seen as one, it stays one.
    pub is_bundled: bool,
    /// Its name is that of a known interview assistant.
    pub is_named_assistant: bool,
    /// Its name is that of a program that runs models on this computer.
    pub is_named_local_runtime: bool,

    // Seconds since the session began in which each thing was seen. The verdicts about use
    // look at the last minute; these do not expire, so evidence that comes and goes is not lost.
    pub hidden_on_screen_seconds: u32,
    pub hidden_off_screen_seconds: u32,
    /// Seconds in which it had a window on screen that capture could see.
    pub shown_seconds: u32,
    pub listening_seconds: u32,
    pub reacting_seconds: u32,
    /// Seconds in which it hid a window on screen while also listening or reacting to input.
    pub hidden_while_following_seconds: u32,
    /// Seconds in which it reached a listed AI service while showing nothing capture can see.
    pub unseen_ai_seconds: u32,
    pub address_connections: u32,
    pub ai_connections: u32,
    /// Whether it ever hid a window on screen close in time to contacting a listed AI service.
    pub hid_around_ai_contact: bool,
    /// The second of the session in which it last hid a window on screen.
    pub last_hidden_at: Option<u64>,
    last_ai_contact_at: Option<u64>,
}

impl History {
    pub fn of(app: &str) -> History {
        History {
            is_named_assistant: is_known_assistant(app),
            is_named_local_runtime: is_local_model_runtime(app),
            ..History::default()
        }
    }

    pub fn hides_from_capture(&self) -> bool {
        self.hidden_on_screen_seconds > 0 || self.hidden_off_screen_seconds > 0
    }

    /// Whether anything about it bears on the AI verdict, its own or a related app's.
    pub fn bears_on_ai(&self) -> bool {
        self.is_named_assistant
            || self.is_named_local_runtime
            || !self.ai_services.is_empty()
            || self.hides_from_capture()
            || self.listening_seconds > 0
            || self.reacting_seconds > 0
    }

    /// The last minute, oldest first.
    pub fn recent(&self) -> &[Sample] {
        &self.samples[self.samples.len().saturating_sub(WINDOW)..]
    }

    /// Nothing to show for a whole history's length, and nothing from earlier that bears on
    /// the AI verdict: going quiet, or quitting, does not clear that part of the record.
    pub fn is_forgettable(&self) -> bool {
        self.samples.len() >= HISTORY_LENGTH && !self.bears_on_ai() && !self.samples.iter().any(Sample::has_evidence)
    }

    /// Adds one second, the `now`-th of the session, dropping the oldest once the history is full.
    pub fn push(&mut self, sample: Sample, now: u64) {
        let was_near = |earlier: Option<u64>| earlier.is_some_and(|at| now.saturating_sub(at) <= TOGETHER_WITHIN);
        if sample.ai_connections > 0 {
            self.hid_around_ai_contact |= was_near(self.last_hidden_at);
            self.last_ai_contact_at = Some(now);
            self.unseen_ai_seconds += u32::from(sample.shown_windows == 0);
        }
        if sample.hidden_windows > 0 {
            self.hid_around_ai_contact |= was_near(self.last_ai_contact_at);
            self.last_hidden_at = Some(now);
            self.hidden_on_screen_seconds += 1;
        }
        self.hidden_off_screen_seconds += u32::from(sample.hidden_off_screen > 0);
        self.shown_seconds += u32::from(sample.shown_windows > 0);
        self.listening_seconds += u32::from(sample.recording);
        self.address_connections = self.address_connections.saturating_add(sample.address_connections);
        self.ai_connections = self.ai_connections.saturating_add(sample.ai_connections);
        self.samples.push(sample);
        keep_newest(&mut self.samples, HISTORY_LENGTH);
    }

    pub fn remember_destinations(&mut self, hosts: &[String]) {
        for host in hosts {
            if !self.hosts.contains(host) {
                self.hosts.push(host.clone());
            }
            if let Some(service) = service_for_host(host).filter(|service| !self.ai_services.contains(service)) {
                self.ai_services.push(service);
            }
        }
        keep_newest(&mut self.hosts, DESTINATIONS_SHOWN);
    }

    /// Takes in the verdict about use for the latest second.
    pub fn settle(&mut self, standing: Standing) {
        let last = self.samples.last();
        let is_hiding = last.is_some_and(|sample| sample.hidden_windows > 0);
        let is_following = standing.reacts_to_input || last.is_some_and(|sample| sample.recording);
        self.hidden_while_following_seconds += u32::from(is_hiding && is_following);
        self.reacting_seconds += u32::from(standing.reacts_to_input);
        *self.totals.entry(standing.assessment).or_default() += 1;
        self.standing = Some(standing);
    }
}

/// Drops the oldest items until at most `length` are left.
pub(super) fn keep_newest<T>(items: &mut Vec<T>, length: usize) {
    let excess = items.len().saturating_sub(length);
    items.drain(..excess);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn standing(reacts_to_input: bool) -> Standing {
        Standing {
            assessment: Assessment::Idle,
            reason: String::new(),
            flags: Vec::new(),
            leaves: Vec::new(),
            is_user_facing: false,
            reacts_to_input,
        }
    }

    fn hiding() -> Sample {
        Sample { hidden_windows: 1, ..Sample::default() }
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
        for second in 0..HISTORY_LENGTH + 5 {
            history.push(Sample { keys: u32::try_from(second).unwrap(), ..Sample::default() }, 0);
        }
        assert_eq!(history.samples.len(), HISTORY_LENGTH);
        assert_eq!(history.samples[0].keys, 5);
        assert_eq!(history.recent().len(), WINDOW);
        assert_eq!(history.recent()[0].keys, 65);
    }

    #[test]
    fn each_kind_of_second_is_counted_once() {
        let mut history = History::default();
        history.push(Sample { hidden_windows: 3, recording: true, ..Sample::default() }, 0);
        history.push(Sample { hidden_off_screen: 2, shown_windows: 4, address_connections: 6, ..Sample::default() }, 1);
        history.push(Sample::default(), 2);
        assert_eq!(history.hidden_on_screen_seconds, 1);
        assert_eq!(history.hidden_off_screen_seconds, 1);
        assert_eq!(history.shown_seconds, 1);
        assert_eq!(history.listening_seconds, 1);
        assert_eq!(history.address_connections, 6);
        assert_eq!(history.last_hidden_at, Some(0));
        assert!(history.hides_from_capture());
        assert!(!History::default().hides_from_capture());
    }

    #[test]
    fn counts_from_the_host_cannot_overflow() {
        let mut history = History::default();
        history.push(Sample { address_connections: u32::MAX, ..Sample::default() }, 0);
        history.push(Sample { address_connections: u32::MAX, ..Sample::default() }, 1);
        assert_eq!(history.address_connections, u32::MAX);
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
        ai_first.push(hiding(), TOGETHER_WITHIN);
        assert!(ai_first.hid_around_ai_contact);

        let mut hiding_first = History::default();
        hiding_first.push(hiding(), 0);
        hiding_first.push(contacting_ai(), TOGETHER_WITHIN);
        assert!(hiding_first.hid_around_ai_contact);

        let mut far_apart = History::default();
        far_apart.push(contacting_ai(), 0);
        far_apart.push(hiding(), TOGETHER_WITHIN + 1);
        far_apart.push(Sample::default(), TOGETHER_WITHIN * 2 + 2);
        far_apart.push(contacting_ai(), TOGETHER_WITHIN * 2 + 3);
        assert!(!far_apart.hid_around_ai_contact);

        let mut same_second = History::default();
        same_second.push(Sample { hidden_windows: 1, ..contacting_ai() }, 7);
        assert!(same_second.hid_around_ai_contact);
    }

    #[test]
    fn destinations_are_remembered_once_and_services_for_the_whole_session() {
        let mut history = History::default();
        let hosts: Vec<String> = ["api.openai.com", "a.example", "b.example", "c.example", "d.example", "a.example"]
            .map(String::from)
            .into();
        history.remember_destinations(&hosts);
        assert_eq!(history.hosts, ["a.example", "b.example", "c.example", "d.example"], "the newest four, each once");
        assert_eq!(history.ai_services.len(), 1, "the service outlives the list of recent destinations");
        history.remember_destinations(&hosts);
        assert_eq!(history.ai_services.len(), 1, "and is remembered once however often it is contacted");
    }

    #[test]
    fn settling_counts_the_assessment_the_reaction_and_hiding_while_following() {
        let mut history = History::default();
        history.push(Sample { hidden_windows: 1, recording: true, ..Sample::default() }, 0);
        history.settle(standing(false));
        history.push(hiding(), 1);
        history.settle(standing(true));
        history.push(hiding(), 2);
        history.settle(standing(false));
        history.push(Sample { recording: true, ..Sample::default() }, 3);
        history.settle(standing(true));
        assert_eq!(history.hidden_while_following_seconds, 2, "hiding while listening, then hiding while reacting");
        assert_eq!(history.reacting_seconds, 2);
        assert_eq!(history.totals[&Assessment::Idle], 4);
    }

    #[test]
    fn a_name_on_the_lists_is_noticed_when_the_history_is_created() {
        assert!(History::of("Cluely").is_named_assistant);
        assert!(History::of("ollama").is_named_local_runtime);
        let ordinary = History::of("Notes");
        assert!(!ordinary.is_named_assistant && !ordinary.is_named_local_runtime && !ordinary.bears_on_ai());
    }

    #[test]
    fn anything_that_bears_on_the_ai_verdict_is_kept_for_the_session() {
        let quiet = |mut history: History| {
            for second in 0..HISTORY_LENGTH as u64 * 2 {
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
        assert!(!quiet(with(Sample { hidden_off_screen: 1, ..Sample::default() })).is_forgettable());
        assert!(!quiet(with(Sample { recording: true, ..Sample::default() })).is_forgettable());
        assert!(!quiet(History::of("Cluely")).is_forgettable());
        assert!(!quiet(History::of("ollama")).is_forgettable());

        let mut contacted = History::default();
        contacted.remember_destinations(&["claude.ai".to_string()]);
        assert!(!quiet(contacted).is_forgettable());

        let mut reacted = History::default();
        reacted.push(Sample::default(), 0);
        reacted.settle(standing(true));
        assert!(!quiet(reacted).is_forgettable());
    }

    #[test]
    fn nothing_is_forgotten_before_a_full_history_or_while_it_still_shows_something() {
        let mut history = History::default();
        for second in 0..HISTORY_LENGTH as u64 - 1 {
            history.push(Sample::default(), second);
        }
        assert!(!history.is_forgettable(), "not yet a full history");
        history.push(Sample { windows: 1, ..Sample::default() }, 500);
        assert!(!history.is_forgettable(), "a window is still within the history");
    }
}
