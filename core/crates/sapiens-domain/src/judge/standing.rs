// SPDX-License-Identifier: AGPL-3.0-only
use crate::evidence::{Surface, Usage};
use crate::plural::plural_suffix;

use super::history::History;
use super::sample::Sample;
use super::usage::{assess, new_connections, Tally};

#[derive(Debug, Clone)]
pub(super) struct Standing {
    pub usage: Usage,
    pub reason: String,
    pub flags: Vec<String>,
    pub surfaces: Vec<Surface>,
    pub is_user_facing: bool,
}

impl Standing {
    pub fn of(history: &History, reaction: Option<String>, is_network_visible: bool) -> Standing {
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

#[cfg(test)]
mod tests {
    use super::*;

    use super::super::examples::{busy, history_of, windowed};

    fn judged(samples: Vec<Sample>) -> Standing {
        Standing::of(&history_of(samples), None, true)
    }

    fn surface<'a>(standing: &'a Standing, name: &str) -> &'a Surface {
        standing.surfaces.iter().find(|surface| surface.name == name).unwrap()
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
        let standing =
            Standing::of(&history_of(vec![Sample::default()]), Some("Reacts to your input: ...".into()), true);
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
        let standing = Standing::of(&history, None, true);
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
        let hidden = Standing::of(&history_of(vec![Sample::default()]), None, false);
        assert_eq!(surface(&hidden, "Network").detail, "Unknown: connections cannot be observed right now");
        let one = judged(vec![Sample { connections: 1, ..Sample::default() }]);
        assert_eq!(surface(&one, "Network").detail, "1 new connection");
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
