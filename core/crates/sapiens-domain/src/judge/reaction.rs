// SPDX-License-Identifier: AGPL-3.0-only
use super::input::InputSecond;
use super::sample::Sample;

const SECONDS_JUST_AFTER_INPUT: usize = 3;
const FEWEST_ANSWERED_BURSTS: u32 = 4;
const FEWEST_SECONDS_OF_EACH_KIND: u32 = 15;
const LEAST_ACTIVE_SHARE_AFTER_INPUT: f64 = 0.5;
const LEAST_RATIO_TO_THE_SHARE_OTHERWISE: f64 = 3.0;

#[derive(Default)]
struct ActiveShare {
    seconds: u32,
    active_seconds: u32,
}

impl ActiveShare {
    fn add(&mut self, is_active: bool) {
        self.seconds += 1;
        self.active_seconds += u32::from(is_active);
    }

    fn rate(&self) -> f64 {
        f64::from(self.active_seconds) / f64::from(self.seconds)
    }
}

pub(super) fn describe(app: &str, samples: &[Sample], input: &[InputSecond]) -> Option<String> {
    let seconds = samples.len().min(input.len());
    let samples = &samples[samples.len() - seconds..];
    let input = &input[input.len() - seconds..];

    let (mut after_input, mut otherwise) = (ActiveShare::default(), ActiveShare::default());
    let mut answered_bursts = 0;
    let mut is_burst_answered = true;
    for (second, sample) in samples.iter().enumerate() {
        let lately = &input[second.saturating_sub(SECONDS_JUST_AFTER_INPUT)..=second];
        let follows_input_elsewhere = lately.iter().any(|input| input.went_elsewhere_than(app));
        let follows_other_input = lately.iter().any(|input| !input.is_quiet() && !input.went_elsewhere_than(app));

        let starts_a_burst = input[second].went_elsewhere_than(app)
            && !second.checked_sub(1).is_some_and(|before| input[before].went_elsewhere_than(app));
        if starts_a_burst {
            is_burst_answered = false;
        }
        if sample.is_focused || follows_other_input {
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

    let is_comparable =
        after_input.seconds >= FEWEST_SECONDS_OF_EACH_KIND && otherwise.seconds >= FEWEST_SECONDS_OF_EACH_KIND;
    if !is_comparable || answered_bursts < FEWEST_ANSWERED_BURSTS {
        return None;
    }
    let (rate, baseline) = (after_input.rate(), otherwise.rate());
    if rate < LEAST_ACTIVE_SHARE_AFTER_INPUT || rate < baseline * LEAST_RATIO_TO_THE_SHARE_OTHERWISE {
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

fn percent(rate: f64) -> u32 {
    #[expect(clippy::cast_sign_loss, reason = "a rate is a share of seconds, which is never below zero")]
    let percent = (rate * 100.0).floor() as u32;
    percent
}

#[cfg(test)]
mod tests {
    use super::*;

    fn busy() -> Sample {
        Sample { cpu: 30.0, ..Sample::default() }
    }

    fn typing_in_the_editor() -> Vec<InputSecond> {
        (0..120)
            .map(|second| if second % 8 == 0 { InputSecond::To("Editor".into()) } else { InputSecond::Quiet })
            .collect()
    }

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
        let busy_after_input_and_in_half_the_other_seconds: Vec<Sample> = (0..120)
            .map(|second| if second % 8 <= 3 || second % 8 >= 6 { busy() } else { Sample::default() })
            .collect();
        assert!(
            describe("Helper", &busy_after_input_and_in_half_the_other_seconds, &typing_in_the_editor()).is_none(),
            "only twice as often as in the other seconds"
        );
    }

    #[test]
    fn one_long_coincidence_is_not_a_reaction() {
        let twenty_seconds_of_typing_in_one_stretch: Vec<InputSecond> = (0..120)
            .map(
                |second| if (40..60).contains(&second) { InputSecond::To("Editor".into()) } else { InputSecond::Quiet },
            )
            .collect();
        let busy_throughout_and_three_seconds_after: Vec<Sample> =
            (0..120).map(|second| if (40..63).contains(&second) { busy() } else { Sample::default() }).collect();
        assert!(describe("Helper", &busy_throughout_and_three_seconds_after, &twenty_seconds_of_typing_in_one_stretch)
            .is_none());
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
            .map(|sample| if sample.is_busy() { Sample { is_focused: true, ..sample } } else { sample })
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
