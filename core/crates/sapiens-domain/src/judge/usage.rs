// SPDX-License-Identifier: AGPL-3.0-only
use crate::evidence::Usage;
use crate::plural::plural_suffix;

use super::sample::Sample;

const FEWEST_BUSY_SECONDS_TO_BE_WORKING: u32 = 5;

pub(super) struct Tally {
    pub seconds: u32,
    pub focused_seconds: u32,
    pub keys: u32,
    pub clicks: u32,
    pub scrolls: u32,
    pub window_seconds: u32,
    pub prominent_seconds: u32,
    pub busy_seconds: u32,
    pub peak_cpu: f64,
    pub connections: u32,
    pub playing_seconds: u32,
    pub microphone_seconds: u32,
}

impl Tally {
    pub fn of(samples: &[Sample]) -> Tally {
        let seconds_where = |test: fn(&Sample) -> bool| samples.iter().filter(|sample| test(sample)).count() as u32;
        let total = |count: fn(&Sample) -> u32| samples.iter().map(count).fold(0, u32::saturating_add);
        Tally {
            seconds: samples.len() as u32,
            focused_seconds: seconds_where(|sample| sample.is_focused),
            keys: total(|sample| sample.keys),
            clicks: total(|sample| sample.clicks),
            scrolls: total(|sample| sample.scrolls),
            window_seconds: seconds_where(|sample| sample.usable_windows > 0),
            prominent_seconds: seconds_where(|sample| sample.is_in_front || sample.is_floating || sample.is_focused),
            busy_seconds: seconds_where(Sample::is_busy),
            peak_cpu: samples.iter().map(|sample| sample.cpu).fold(0.0, f64::max),
            connections: total(|sample| sample.connections),
            playing_seconds: seconds_where(|sample| sample.is_playing),
            microphone_seconds: seconds_where(|sample| sample.is_using_microphone),
        }
    }

    fn had_input(&self) -> bool {
        self.keys > 0 || self.clicks > 0 || self.scrolls > 0
    }

    pub fn is_working(&self) -> bool {
        self.busy_seconds >= FEWEST_BUSY_SECONDS_TO_BE_WORKING || self.connections > 0
    }

    fn work(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if self.busy_seconds >= FEWEST_BUSY_SECONDS_TO_BE_WORKING {
            parts.push(format!("processor busy {}s", self.busy_seconds));
        }
        if self.connections > 0 {
            parts.push(new_connections(self.connections));
        }
        parts.join(" and ")
    }
}

pub(super) fn assess(tally: &Tally) -> (Usage, String) {
    let has_window = tally.window_seconds > 0;
    if tally.focused_seconds > 0 && tally.had_input() {
        (Usage::ActiveUse, "You typed, clicked or scrolled in it while it had focus.".into())
    } else if tally.microphone_seconds > 0 {
        (Usage::PassiveUse, "No input reached it, but it is using the microphone.".into())
    } else if tally.playing_seconds > 0 && has_window {
        (
            Usage::PassiveUse,
            "No input reached it, but it is playing audio with a window on screen: likely watching or listening."
                .into(),
        )
    } else if tally.playing_seconds > 0 {
        (Usage::PassiveUse, "No window and no input, but it is playing audio: likely listening.".into())
    } else if tally.focused_seconds > 0 {
        (Usage::PassiveUse, "It has focus but received no typing or clicks: likely reading or watching.".into())
    } else if tally.prominent_seconds > 0 && tally.is_working() {
        let work = tally.work();
        (
            Usage::PassiveUse,
            format!(
                "No focus or input, but it is on top and working ({work}): its content is probably changing in view."
            ),
        )
    } else if tally.is_working() && has_window {
        let work = tally.work();
        (Usage::Background, format!("Its window is behind others and no input reached it, but it is working ({work})."))
    } else if tally.is_working() {
        let work = tally.work();
        (Usage::Background, format!("It has no window on screen and no input reached it, but it is working ({work})."))
    } else if has_window {
        (Usage::Idle, "Open on screen, but nothing is happening on any surface.".into())
    } else {
        (Usage::Idle, "Running, with every surface quiet.".into())
    }
}

pub(super) fn new_connections(count: u32) -> String {
    format!("{count} new connection{}", plural_suffix(count))
}

#[cfg(test)]
mod tests {
    use super::*;

    use super::super::examples::{busy, history_of, windowed};

    struct Assessed {
        usage: Usage,
        reason: String,
    }

    fn judged(samples: Vec<Sample>) -> Assessed {
        let (usage, reason) = assess(&Tally::of(history_of(samples).the_last_minute()));
        Assessed { usage, reason }
    }

    #[test]
    fn input_while_focused_is_active_use_whichever_kind_of_input_it_was() {
        for sample in [
            Sample { is_focused: true, keys: 1, ..Sample::default() },
            Sample { is_focused: true, clicks: 1, ..Sample::default() },
            Sample { is_focused: true, scrolls: 1, ..Sample::default() },
        ] {
            let standing = judged(vec![sample]);
            assert_eq!(standing.usage, Usage::ActiveUse);
            assert_eq!(standing.reason, "You typed, clicked or scrolled in it while it had focus.");
        }
    }

    #[test]
    fn each_kind_of_passive_use_is_told_apart() {
        let cases = [
            (
                Sample { is_using_microphone: true, ..Sample::default() },
                "No input reached it, but it is using the microphone.",
            ),
            (
                Sample { is_playing: true, ..windowed() },
                "No input reached it, but it is playing audio with a window on screen: likely watching or listening.",
            ),
            (
                Sample { is_playing: true, ..Sample::default() },
                "No window and no input, but it is playing audio: likely listening.",
            ),
            (
                Sample { is_focused: true, ..Sample::default() },
                "It has focus but received no typing or clicks: likely reading or watching.",
            ),
            (
                Sample { is_in_front: true, connections: 1, ..windowed() },
                "No focus or input, but it is on top and working (1 new connection): its content is probably changing \
                 in view.",
            ),
            (
                Sample { is_floating: true, connections: 2, ..windowed() },
                "No focus or input, but it is on top and working (2 new connections): its content is probably \
                 changing in view.",
            ),
        ];
        for (sample, reason) in cases {
            let standing = judged(vec![sample]);
            assert_eq!((standing.usage, standing.reason.as_str()), (Usage::PassiveUse, reason));
        }
    }

    #[test]
    fn the_microphone_outranks_audio_and_audio_outranks_mere_focus() {
        let both =
            judged(vec![Sample { is_using_microphone: true, is_playing: true, is_focused: true, ..Sample::default() }]);
        assert!(both.reason.contains("microphone"));
        let playing = judged(vec![Sample { is_playing: true, is_focused: true, ..Sample::default() }]);
        assert!(playing.reason.contains("playing audio"));
    }

    #[test]
    fn work_out_of_view_is_background_with_or_without_a_window() {
        let behind = judged(vec![Sample { connections: 1, ..windowed() }]);
        assert_eq!(behind.usage, Usage::Background);
        assert_eq!(
            behind.reason,
            "Its window is behind others and no input reached it, but it is working (1 new connection)."
        );

        let windowless = judged(vec![busy(); 5]);
        assert_eq!(windowless.usage, Usage::Background);
        assert_eq!(
            windowless.reason,
            "It has no window on screen and no input reached it, but it is working (processor busy 5s)."
        );
    }

    #[test]
    fn working_takes_five_busy_seconds_or_any_connection() {
        assert_eq!(judged(vec![busy(); 4]).usage, Usage::Idle);
        assert_eq!(judged(vec![busy(); 5]).usage, Usage::Background);
        let mut samples = vec![busy(); 6];
        samples[0].connections = 3;
        assert!(judged(samples).reason.contains("(processor busy 6s and 3 new connections)"));
    }

    #[test]
    fn nothing_happening_is_idle_with_or_without_a_window() {
        let open = judged(vec![windowed()]);
        assert_eq!(open.usage, Usage::Idle);
        assert_eq!(open.reason, "Open on screen, but nothing is happening on any surface.");
        let running = judged(vec![Sample::default()]);
        assert_eq!(running.usage, Usage::Idle);
        assert_eq!(running.reason, "Running, with every surface quiet.");
    }

    #[test]
    fn only_the_last_minute_counts() {
        let mut samples = vec![Sample { is_focused: true, keys: 5, ..Sample::default() }];
        samples.extend(vec![Sample::default(); 60]);
        assert_eq!(judged(samples).usage, Usage::Idle);
    }
}
