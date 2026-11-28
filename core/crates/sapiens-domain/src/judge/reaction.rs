// SPDX-License-Identifier: AGPL-3.0-only

//! Does an app's activity follow the user's input?

use super::input::InputSecond;
use super::sample::Sample;

/// How many seconds after input still count as "just after". A program can wait a moment
/// before it does its work.
const DELAY: usize = 3;
/// The input must come in at least this many separate bursts that the app answered. One
/// burst followed by activity is a coincidence; several are a pattern.
const ENOUGH_BURSTS: u32 = 4;
/// There must be at least this many seconds of each kind (after input, and not) to compare.
const ENOUGH_SECONDS: u32 = 15;
/// The app must be active in at least this share of the seconds after input.
const MINIMUM_RATE: f64 = 0.5;
/// And that share must be at least this many times its share in the other seconds.
const MINIMUM_RATIO: f64 = 3.0;

/// How often the app was active, out of how many seconds.
#[derive(Default)]
struct Share {
    seconds: u32,
    active: u32,
}

impl Share {
    fn add(&mut self, is_active: bool) {
        self.seconds += 1;
        self.active += u32::from(is_active);
    }

    fn rate(&self) -> f64 {
        f64::from(self.active) / f64::from(self.seconds)
    }
}

/// Describes the reaction, if there is one: the app's activity rises just after the user
/// types or clicks in a different app.
///
/// Only input known to have gone to another app counts. Seconds that follow input to this
/// app, or input whose receiver is unknown, are left out altogether, as are seconds in which
/// this app had focus: being busy while you type into it is not a reaction.
pub(super) fn describe(app: &str, samples: &[Sample], input: &[InputSecond]) -> Option<String> {
    let seconds = samples.len().min(input.len());
    let samples = &samples[samples.len() - seconds..];
    let input = &input[input.len() - seconds..];

    let (mut after_input, mut otherwise) = (Share::default(), Share::default());
    let mut answered_bursts = 0;
    let mut is_burst_answered = true;
    for (second, sample) in samples.iter().enumerate() {
        let lately = &input[second.saturating_sub(DELAY)..=second];
        let follows_input_elsewhere = lately.iter().any(|input| input.went_elsewhere_than(app));
        let follows_other_input = lately.iter().any(|input| !input.is_quiet() && !input.went_elsewhere_than(app));

        let starts_a_burst = input[second].went_elsewhere_than(app)
            && !second.checked_sub(1).is_some_and(|before| input[before].went_elsewhere_than(app));
        if starts_a_burst {
            is_burst_answered = false;
        }
        if sample.focused || follows_other_input {
            continue;
        }
        if follows_input_elsewhere {
            after_input.add(sample.is_active());
            if sample.is_active() && !is_burst_answered {
                is_burst_answered = true;
                answered_bursts += 1;
            }
        } else {
            otherwise.add(sample.is_active());
        }
    }

    let is_comparable = after_input.seconds >= ENOUGH_SECONDS && otherwise.seconds >= ENOUGH_SECONDS;
    if !is_comparable || answered_bursts < ENOUGH_BURSTS {
        return None;
    }
    let (rate, baseline) = (after_input.rate(), otherwise.rate());
    if rate < MINIMUM_RATE || rate < baseline * MINIMUM_RATIO {
        return None;
    }
    Some(format!(
        "Reacts to your input: it became active after {answered_bursts} separate bursts of typing or clicking in \
         other apps, and was active in {}% of the seconds just after them against {}% of the other seconds. That \
         shows it responds to input, not that it records it.",
        percent(rate),
        percent(baseline)
    ))
}

/// A share between 0 and 1 as a whole percentage, rounded down.
fn percent(rate: f64) -> u32 {
    // The cast saturates, and a rate is never negative.
    #[allow(clippy::cast_sign_loss)]
    let percent = (rate * 100.0).floor() as u32;
    percent
}

#[cfg(test)]
mod tests {
    use super::*;

    fn busy() -> Sample {
        Sample { cpu: 30.0, ..Sample::default() }
    }

    /// A user who types into the editor one second in every eight, for two minutes.
    fn typing_in_the_editor() -> Vec<InputSecond> {
        (0..120)
            .map(|second| if second % 8 == 0 { InputSecond::To("Editor".into()) } else { InputSecond::Quiet })
            .collect()
    }

    /// An app that is busy in the given seconds of every eight.
    fn busy_in(seconds_of_eight: std::ops::RangeInclusive<usize>) -> Vec<Sample> {
        (0..120)
            .map(|second| if seconds_of_eight.contains(&(second % 8)) { busy() } else { Sample::default() })
            .collect()
    }

    #[test]
    fn activity_after_many_bursts_of_typing_elsewhere_is_a_reaction() {
        let reaction = describe("Helper", &busy_in(1..=3), &typing_in_the_editor()).unwrap();
        assert!(reaction.starts_with("Reacts to your input: it became active after 15 separate bursts"), "{reaction}");
        assert!(
            reaction.contains("active in 75% of the seconds just after them against 0% of the other seconds"),
            "{reaction}"
        );
    }

    #[test]
    fn being_active_in_too_small_a_share_of_the_seconds_after_input_is_not() {
        assert!(describe("Helper", &busy_in(2..=2), &typing_in_the_editor()).is_none(), "one second in four");
        assert!(describe("Helper", &busy_in(2..=3), &typing_in_the_editor()).is_some(), "exactly half");
    }

    #[test]
    fn steady_work_is_not_a_reaction() {
        assert!(describe("Helper", &vec![busy(); 120], &typing_in_the_editor()).is_none());
        // Active in every second after input, but also in half of the others: only twice as often.
        let mostly_busy: Vec<Sample> = (0..120)
            .map(|second| if second % 8 <= 3 || second % 8 >= 6 { busy() } else { Sample::default() })
            .collect();
        assert!(describe("Helper", &mostly_busy, &typing_in_the_editor()).is_none());
    }

    #[test]
    fn one_long_coincidence_is_not_a_reaction() {
        // Twenty seconds of typing in one stretch, with the app busy throughout and for a while after.
        let input: Vec<InputSecond> = (0..120)
            .map(
                |second| if (40..60).contains(&second) { InputSecond::To("Editor".into()) } else { InputSecond::Quiet },
            )
            .collect();
        let samples: Vec<Sample> =
            (0..120).map(|second| if (40..63).contains(&second) { busy() } else { Sample::default() }).collect();
        assert!(describe("Helper", &samples, &input).is_none());
    }

    #[test]
    fn three_answered_bursts_are_not_enough_and_four_are() {
        let bursts = |count: usize| -> (Vec<Sample>, Vec<InputSecond>) {
            let starts: Vec<usize> = (0..count).map(|burst| 10 + burst * 20).collect();
            let input = (0..120)
                .map(|second| {
                    if starts.iter().any(|start| (*start..start + 4).contains(&second)) {
                        InputSecond::To("Editor".into())
                    } else {
                        InputSecond::Quiet
                    }
                })
                .collect();
            let samples = (0..120)
                .map(|second| {
                    if starts.iter().any(|start| (*start..start + 7).contains(&second)) {
                        busy()
                    } else {
                        Sample::default()
                    }
                })
                .collect();
            (samples, input)
        };
        let (samples, input) = bursts(3);
        assert!(describe("Helper", &samples, &input).is_none());
        let (samples, input) = bursts(4);
        assert!(describe("Helper", &samples, &input).unwrap().contains("after 4 separate bursts"));
    }

    #[test]
    fn the_app_being_typed_into_is_not_reacting() {
        assert!(describe("Editor", &busy_in(1..=3), &typing_in_the_editor()).is_none());
    }

    #[test]
    fn input_with_no_known_receiver_proves_nothing() {
        let unattributed: Vec<InputSecond> = (0..120)
            .map(|second| if second % 8 == 0 { InputSecond::Unattributed } else { InputSecond::Quiet })
            .collect();
        assert!(describe("Helper", &busy_in(1..=3), &unattributed).is_none());
    }

    #[test]
    fn being_busy_while_it_has_focus_is_not_a_reaction() {
        let samples: Vec<Sample> = busy_in(1..=3)
            .into_iter()
            .map(|sample| if sample.is_busy() { Sample { focused: true, ..sample } } else { sample })
            .collect();
        assert!(describe("Helper", &samples, &typing_in_the_editor()).is_none());
    }

    #[test]
    fn there_must_be_seconds_of_both_kinds_to_compare() {
        let always: Vec<InputSecond> = vec![InputSecond::To("Editor".into()); 120];
        assert!(describe("Helper", &vec![busy(); 120], &always).is_none(), "the user never stopped typing");
        assert!(
            describe("Helper", &vec![busy(); 120], &vec![InputSecond::Quiet; 120]).is_none(),
            "the user never typed"
        );
    }

    #[test]
    fn histories_of_different_lengths_are_compared_over_their_shared_end() {
        assert!(describe("Helper", &busy_in(1..=3)[40..], &typing_in_the_editor()).is_some());
        assert!(describe("Helper", &busy_in(1..=3), &typing_in_the_editor()[40..]).is_some());
        assert!(describe("Helper", &[], &typing_in_the_editor()).is_none());
        assert!(describe("Helper", &busy_in(1..=3), &[]).is_none());
    }

    #[test]
    fn percentages_round_down() {
        assert_eq!(percent(0.999), 99);
        assert_eq!(percent(1.0), 100);
        assert_eq!(percent(0.0), 0);
    }
}
