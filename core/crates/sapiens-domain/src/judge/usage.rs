// SPDX-License-Identifier: AGPL-3.0-only
use crate::evidence::{Surface, Usage};

use super::history::History;
use super::sample::Sample;
use super::standing::Standing;
use crate::wording::plural_suffix;

const BUSY_SECONDS_TO_BE_WORKING: u32 = 5;

struct Tally {
    seconds: u32,
    focused_seconds: u32,
    keys: u32,
    clicks: u32,
    scrolls: u32,
    window_seconds: u32,
    prominent_seconds: u32,
    busy_seconds: u32,
    peak_cpu: f64,
    connections: u32,
    playing_seconds: u32,
    microphone_seconds: u32,
}

impl Tally {
    fn of(samples: &[Sample]) -> Tally {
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

    fn is_working(&self) -> bool {
        self.busy_seconds >= BUSY_SECONDS_TO_BE_WORKING || self.connections > 0
    }

    fn work(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if self.busy_seconds >= BUSY_SECONDS_TO_BE_WORKING {
            parts.push(format!("processor busy {}s", self.busy_seconds));
        }
        if self.connections > 0 {
            parts.push(new_connections(self.connections));
        }
        parts.join(" and ")
    }
}

pub(super) fn judge(history: &History, reaction: Option<String>, is_network_visible: bool) -> Standing {
    let tally = Tally::of(history.the_last_minute());
    let last = history.the_last_minute().last().cloned().unwrap_or_default();
    let (usage, reason) = assess(&tally);
    Standing {
        usage,
        reason,
        flags: privacy_flags(&tally, &last, reaction),
        surfaces: surfaces(&tally, &last, &history.destinations_shown, is_network_visible),
        is_user_facing: tally.window_seconds > 0
            || tally.focused_seconds > 0
            || tally.playing_seconds > 0
            || tally.microphone_seconds > 0,
    }
}

fn assess(tally: &Tally) -> (Usage, String) {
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

fn privacy_flags(tally: &Tally, last: &Sample, reaction: Option<String>) -> Vec<String> {
    let mut flags: Vec<String> = Vec::new();
    if last.on_screen_windows_hidden_from_capture > 0 {
        let (noun, pronoun) =
            if last.on_screen_windows_hidden_from_capture == 1 { ("window", "it") } else { ("windows", "them") };
        flags.push(format!(
            "Has {} {noun} hidden from screen capture: screenshots and screen sharing will not show {pronoun}.",
            last.on_screen_windows_hidden_from_capture
        ));
    }
    if tally.microphone_seconds > 0 {
        flags.push("Used the microphone in the last minute.".into());
    }
    if tally.is_working() && tally.window_seconds == 0 && tally.playing_seconds == 0 {
        flags.push("Working with no window on screen.".into());
    }
    flags.extend(reaction);
    flags
}

fn surfaces(tally: &Tally, last: &Sample, destinations: &[String], is_network_visible: bool) -> Vec<Surface> {
    let seconds = tally.seconds;
    let surface = |name: &str, is_active: bool, detail_when_active: String, detail_when_quiet: &str| Surface {
        name: name.to_string(),
        is_active,
        detail: if is_active { detail_when_active } else { detail_when_quiet.to_string() },
    };
    vec![
        Surface { name: "Display".into(), is_active: last.usable_windows > 0, detail: display(tally, last) },
        surface(
            "Focus and input",
            tally.focused_seconds > 0,
            format!(
                "In focus {}s of the last {seconds}: {} keys, {} clicks, {} scrolls",
                tally.focused_seconds, tally.keys, tally.clicks, tally.scrolls
            ),
            "Not in focus; no input reached it",
        ),
        surface(
            "Processor",
            tally.busy_seconds > 0,
            format!("Busy {}s of the last {seconds}, peak {}% of a core", tally.busy_seconds, tally.peak_cpu.round()),
            "Quiet",
        ),
        surface(
            "Network",
            tally.connections > 0,
            network(tally.connections, destinations),
            if is_network_visible { "No new connections" } else { "Unknown: connections cannot be observed right now" },
        ),
        surface(
            "Audio",
            tally.playing_seconds > 0,
            format!("Playing {}s of the last {seconds}", tally.playing_seconds),
            "Silent",
        ),
        surface(
            "Microphone",
            tally.microphone_seconds > 0,
            format!("In use {}s of the last {seconds}", tally.microphone_seconds),
            "Not in use",
        ),
    ]
}

fn display(tally: &Tally, last: &Sample) -> String {
    if last.usable_windows == 0 {
        return if tally.window_seconds > 0 {
            format!("No window now (had one {}s of the last {})", tally.window_seconds, tally.seconds)
        } else {
            "No window on screen".to_string()
        };
    }
    let place = if last.is_in_front {
        "in front"
    } else if last.is_floating {
        "floating above other apps"
    } else {
        "behind other windows"
    };
    let hidden = match last.on_screen_windows_hidden_from_capture {
        0 => String::new(),
        hidden => format!("; {hidden} hidden from screen capture"),
    };
    format!("{} window{}, {place}{hidden}", last.usable_windows, plural_suffix(last.usable_windows))
}

fn network(connections: u32, destinations: &[String]) -> String {
    if destinations.is_empty() {
        new_connections(connections)
    } else {
        format!("{}: {}", new_connections(connections), destinations.join(", "))
    }
}

fn new_connections(count: u32) -> String {
    format!("{count} new connection{}", plural_suffix(count))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn history_of(samples: Vec<Sample>) -> History {
        let mut history = History::default();
        for (second, sample) in samples.into_iter().enumerate() {
            history.push(sample, second as u64);
        }
        history
    }

    fn judged(samples: Vec<Sample>) -> Standing {
        judge(&history_of(samples), None, true)
    }

    fn windowed() -> Sample {
        Sample { usable_windows: 1, ..Sample::default() }
    }

    fn busy() -> Sample {
        Sample { cpu: 9.0, ..Sample::default() }
    }

    fn surface<'a>(standing: &'a Standing, name: &str) -> &'a Surface {
        standing.surfaces.iter().find(|surface| surface.name == name).unwrap()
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
    fn user_facing_means_a_window_focus_or_sound() {
        assert!(!judged(vec![busy(); 9]).is_user_facing);
        for sample in [
            windowed(),
            Sample { is_focused: true, ..Sample::default() },
            Sample { is_playing: true, ..Sample::default() },
            Sample { is_using_microphone: true, ..Sample::default() },
        ] {
            assert!(judged(vec![sample]).is_user_facing);
        }
    }

    #[test]
    fn huge_counts_from_the_host_are_added_without_overflowing() {
        let flood = Sample {
            is_focused: true,
            keys: u32::MAX,
            clicks: u32::MAX,
            scrolls: u32::MAX,
            connections: u32::MAX,
            ..Sample::default()
        };
        let standing = judged(vec![flood; 3]);
        assert_eq!(standing.usage, Usage::ActiveUse);
        assert!(surface(&standing, "Network").detail.starts_with("4294967295 new connections"));
    }

    #[test]
    fn hidden_windows_are_flagged_in_the_singular_and_the_plural() {
        let one = judged(vec![Sample { on_screen_windows_hidden_from_capture: 1, ..Sample::default() }]);
        assert_eq!(
            one.flags,
            ["Has 1 window hidden from screen capture: screenshots and screen sharing will not show it."]
        );
        let two = judged(vec![Sample { on_screen_windows_hidden_from_capture: 2, ..Sample::default() }]);
        assert_eq!(
            two.flags,
            ["Has 2 windows hidden from screen capture: screenshots and screen sharing will not show them."]
        );
        let earlier =
            judged(vec![Sample { on_screen_windows_hidden_from_capture: 1, ..Sample::default() }, Sample::default()]);
        assert_eq!(earlier.flags, Vec::<String>::new(), "the flag describes what is hidden right now");
    }

    #[test]
    fn the_microphone_and_windowless_work_are_flagged() {
        let flags = |sample: Sample| judged(vec![sample]).flags;
        assert_eq!(
            flags(Sample { is_using_microphone: true, ..Sample::default() }),
            ["Used the microphone in the last minute."]
        );
        assert_eq!(flags(Sample { connections: 1, ..Sample::default() }), ["Working with no window on screen."]);
        assert_eq!(flags(Sample { connections: 1, ..windowed() }), Vec::<String>::new());
        assert_eq!(flags(Sample { connections: 1, is_playing: true, ..Sample::default() }), Vec::<String>::new());
        assert_eq!(judged(vec![busy(); 4]).flags, Vec::<String>::new(), "not working yet");
    }

    #[test]
    fn a_reaction_is_passed_on_as_a_flag() {
        let standing = judge(&history_of(vec![Sample::default()]), Some("Reacts to your input: ...".into()), true);
        assert_eq!(standing.flags, ["Reacts to your input: ..."]);
    }

    #[test]
    fn there_are_always_the_same_six_surfaces_and_quiet_ones_say_so() {
        let standing = judged(vec![Sample::default()]);
        let details: Vec<(&str, bool, &str)> = standing
            .surfaces
            .iter()
            .map(|surface| (surface.name.as_str(), surface.is_active, surface.detail.as_str()))
            .collect();
        assert_eq!(
            details,
            [
                ("Display", false, "No window on screen"),
                ("Focus and input", false, "Not in focus; no input reached it"),
                ("Processor", false, "Quiet"),
                ("Network", false, "No new connections"),
                ("Audio", false, "Silent"),
                ("Microphone", false, "Not in use"),
            ]
        );
    }

    #[test]
    fn active_surfaces_say_how_much() {
        let sample = Sample {
            is_focused: true,
            keys: 7,
            clicks: 2,
            scrolls: 1,
            cpu: 41.6,
            connections: 2,
            is_playing: true,
            is_using_microphone: true,
            is_in_front: true,
            ..windowed()
        };
        let mut history = history_of(vec![sample.clone(), sample]);
        history.remember_destinations(&["a.example".to_string(), "b.example".to_string()]);
        let standing = judge(&history, None, true);
        let details: Vec<&str> = standing.surfaces.iter().map(|surface| surface.detail.as_str()).collect();
        assert!(standing.surfaces.iter().all(|surface| surface.is_active));
        assert_eq!(
            details,
            [
                "1 window, in front",
                "In focus 2s of the last 2: 14 keys, 4 clicks, 2 scrolls",
                "Busy 2s of the last 2, peak 42% of a core",
                "4 new connections: a.example, b.example",
                "Playing 2s of the last 2",
                "In use 2s of the last 2",
            ]
        );
    }

    #[test]
    fn the_display_surface_says_where_the_windows_are() {
        let display = |samples: Vec<Sample>| surface(&judged(samples), "Display").detail.clone();
        assert_eq!(
            display(vec![Sample { is_floating: true, usable_windows: 2, ..Sample::default() }]),
            "2 windows, floating above other apps"
        );
        assert_eq!(display(vec![windowed()]), "1 window, behind other windows");
        assert_eq!(
            display(vec![Sample { on_screen_windows_hidden_from_capture: 1, is_in_front: true, ..windowed() }]),
            "1 window, in front; 1 hidden from screen capture"
        );
        assert_eq!(
            display(vec![windowed(), windowed(), Sample::default()]),
            "No window now (had one 2s of the last 3)"
        );
    }

    #[test]
    fn the_network_surface_tells_no_connections_from_no_view() {
        let hidden = judge(&history_of(vec![Sample::default()]), None, false);
        assert_eq!(surface(&hidden, "Network").detail, "Unknown: connections cannot be observed right now");
        let one = judged(vec![Sample { connections: 1, ..Sample::default() }]);
        assert_eq!(surface(&one, "Network").detail, "1 new connection");
    }

    #[test]
    fn only_the_last_minute_counts() {
        let mut samples = vec![Sample { is_focused: true, keys: 5, ..Sample::default() }];
        samples.extend(vec![Sample::default(); 60]);
        assert_eq!(judged(samples).usage, Usage::Idle);
    }

    #[test]
    fn the_last_minute_is_sixty_seconds_and_its_oldest_second_still_counts() {
        let mut samples = vec![Sample { is_focused: true, keys: 5, ..Sample::default() }];
        samples.extend(vec![Sample::default(); 59]);
        let standing = judged(samples);
        assert_eq!(standing.usage, Usage::ActiveUse);
        assert!(surface(&standing, "Focus and input").detail.starts_with("In focus 1s of the last 60"));
    }
}
