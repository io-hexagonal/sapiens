// SPDX-License-Identifier: AGPL-3.0-only

//! How is an app being used? The assessment, its privacy flags and its six leaves.

use crate::evidence::{Assessment, EvidenceLeaf};

use super::history::History;
use super::sample::Sample;
use super::standing::Standing;
use super::wording::plural;

/// An app counts as working once it has been busy for this many seconds of the last minute,
/// or has opened any connection in it.
const BUSY_SECONDS_TO_BE_WORKING: u32 = 5;

/// The last minute of one app, added up.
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
    recording_seconds: u32,
}

impl Tally {
    fn of(recent: &[Sample]) -> Tally {
        let seconds_where = |test: fn(&Sample) -> bool| recent.iter().filter(|sample| test(sample)).count() as u32;
        // Counts come from the host and can be anything, so they are added without overflowing.
        let total = |count: fn(&Sample) -> u32| recent.iter().map(count).fold(0, u32::saturating_add);
        Tally {
            seconds: recent.len() as u32,
            focused_seconds: seconds_where(|sample| sample.focused),
            keys: total(|sample| sample.keys),
            clicks: total(|sample| sample.clicks),
            scrolls: total(|sample| sample.scrolls),
            window_seconds: seconds_where(|sample| sample.windows > 0),
            prominent_seconds: seconds_where(|sample| sample.in_front || sample.floating || sample.focused),
            busy_seconds: seconds_where(Sample::is_busy),
            peak_cpu: recent.iter().map(|sample| sample.cpu).fold(0.0, f64::max),
            connections: total(|sample| sample.connections),
            playing_seconds: seconds_where(|sample| sample.playing),
            recording_seconds: seconds_where(|sample| sample.recording),
        }
    }

    fn had_input(&self) -> bool {
        self.keys > 0 || self.clicks > 0 || self.scrolls > 0
    }

    fn is_working(&self) -> bool {
        self.busy_seconds >= BUSY_SECONDS_TO_BE_WORKING || self.connections > 0
    }

    /// "processor busy 12s and 3 new connections".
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

/// Judges how one app stands as of its latest second. `reaction` is the description of its
/// reaction to input, when it has one.
pub(super) fn judge(history: &History, reaction: Option<String>, is_network_visible: bool) -> Standing {
    let tally = Tally::of(history.recent());
    let last = history.recent().last().cloned().unwrap_or_default();
    let (assessment, reason) = assess(&tally);
    let reacts_to_input = reaction.is_some();
    Standing {
        assessment,
        reason,
        flags: flags(&tally, &last, reaction),
        leaves: leaves(&tally, &last, &history.hosts, is_network_visible),
        is_user_facing: tally.window_seconds > 0
            || tally.focused_seconds > 0
            || tally.playing_seconds > 0
            || tally.recording_seconds > 0,
        reacts_to_input,
    }
}

/// The verdict: which leaves are active together.
fn assess(tally: &Tally) -> (Assessment, String) {
    let has_window = tally.window_seconds > 0;
    if tally.focused_seconds > 0 && tally.had_input() {
        (Assessment::ActiveUse, "You typed, clicked or scrolled in it while it had focus.".into())
    } else if tally.recording_seconds > 0 {
        (Assessment::PassiveUse, "No input reached it, but it is using the microphone.".into())
    } else if tally.playing_seconds > 0 && has_window {
        (
            Assessment::PassiveUse,
            "No input reached it, but it is playing audio with a window on screen: likely watching or listening."
                .into(),
        )
    } else if tally.playing_seconds > 0 {
        (Assessment::PassiveUse, "No window and no input, but it is playing audio: likely listening.".into())
    } else if tally.focused_seconds > 0 {
        (Assessment::PassiveUse, "It has focus but received no typing or clicks: likely reading or watching.".into())
    } else if tally.prominent_seconds > 0 && tally.is_working() {
        let work = tally.work();
        (
            Assessment::PassiveUse,
            format!(
                "No focus or input, but it is on top and working ({work}): its content is probably changing in view."
            ),
        )
    } else if tally.is_working() && has_window {
        let work = tally.work();
        (
            Assessment::Background,
            format!("Its window is behind others and no input reached it, but it is working ({work})."),
        )
    } else if tally.is_working() {
        let work = tally.work();
        (
            Assessment::Background,
            format!("It has no window on screen and no input reached it, but it is working ({work})."),
        )
    } else if has_window {
        (Assessment::Idle, "Open on screen, but nothing is happening on any surface.".into())
    } else {
        (Assessment::Idle, "Running, with every surface quiet.".into())
    }
}

/// Things worth a second look from a privacy point of view.
fn flags(tally: &Tally, last: &Sample, reaction: Option<String>) -> Vec<String> {
    let mut flags: Vec<String> = Vec::new();
    if last.hidden_windows > 0 {
        let (noun, pronoun) = if last.hidden_windows == 1 { ("window", "it") } else { ("windows", "them") };
        flags.push(format!(
            "Has {} {noun} hidden from screen capture: screenshots and screen sharing will not show {pronoun}.",
            last.hidden_windows
        ));
    }
    if tally.recording_seconds > 0 {
        flags.push("Used the microphone in the last minute.".into());
    }
    if tally.is_working() && tally.window_seconds == 0 && tally.playing_seconds == 0 {
        flags.push("Working with no window on screen.".into());
    }
    flags.extend(reaction);
    flags
}

/// The six surfaces, always the same six so quiet ones are visible too.
fn leaves(tally: &Tally, last: &Sample, hosts: &[String], is_network_visible: bool) -> Vec<EvidenceLeaf> {
    let seconds = tally.seconds;
    let leaf = |name: &str, is_active: bool, active: String, quiet: &str| EvidenceLeaf {
        name: name.to_string(),
        active: is_active,
        detail: if is_active { active } else { quiet.to_string() },
    };
    vec![
        EvidenceLeaf { name: "Display".into(), active: last.windows > 0, detail: display(tally, last) },
        leaf(
            "Focus and input",
            tally.focused_seconds > 0,
            format!(
                "In focus {}s of the last {seconds}: {} keys, {} clicks, {} scrolls",
                tally.focused_seconds, tally.keys, tally.clicks, tally.scrolls
            ),
            "Not in focus; no input reached it",
        ),
        leaf(
            "Processor",
            tally.busy_seconds > 0,
            format!("Busy {}s of the last {seconds}, peak {}% of a core", tally.busy_seconds, tally.peak_cpu.round()),
            "Quiet",
        ),
        leaf(
            "Network",
            tally.connections > 0,
            network(tally.connections, hosts),
            if is_network_visible { "No new connections" } else { "Unknown: connections cannot be observed right now" },
        ),
        leaf(
            "Audio",
            tally.playing_seconds > 0,
            format!("Playing {}s of the last {seconds}", tally.playing_seconds),
            "Silent",
        ),
        leaf(
            "Microphone",
            tally.recording_seconds > 0,
            format!("In use {}s of the last {seconds}", tally.recording_seconds),
            "Not in use",
        ),
    ]
}

fn display(tally: &Tally, last: &Sample) -> String {
    if last.windows == 0 {
        return if tally.window_seconds > 0 {
            format!("No window now (had one {}s of the last {})", tally.window_seconds, tally.seconds)
        } else {
            "No window on screen".to_string()
        };
    }
    let place = if last.in_front {
        "in front"
    } else if last.floating {
        "floating above other apps"
    } else {
        "behind other windows"
    };
    let hidden = match last.hidden_windows {
        0 => String::new(),
        hidden => format!("; {hidden} hidden from screen capture"),
    };
    format!("{} window{}, {place}{hidden}", last.windows, plural(last.windows))
}

fn network(connections: u32, hosts: &[String]) -> String {
    if hosts.is_empty() {
        new_connections(connections)
    } else {
        format!("{}: {}", new_connections(connections), hosts.join(", "))
    }
}

fn new_connections(count: u32) -> String {
    format!("{count} new connection{}", plural(count))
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
        Sample { windows: 1, ..Sample::default() }
    }

    fn busy() -> Sample {
        Sample { cpu: 9.0, ..Sample::default() }
    }

    fn leaf<'a>(standing: &'a Standing, name: &str) -> &'a EvidenceLeaf {
        standing.leaves.iter().find(|leaf| leaf.name == name).unwrap()
    }

    #[test]
    fn input_while_focused_is_active_use_whichever_kind_of_input_it_was() {
        for sample in [
            Sample { focused: true, keys: 1, ..Sample::default() },
            Sample { focused: true, clicks: 1, ..Sample::default() },
            Sample { focused: true, scrolls: 1, ..Sample::default() },
        ] {
            let standing = judged(vec![sample]);
            assert_eq!(standing.assessment, Assessment::ActiveUse);
            assert_eq!(standing.reason, "You typed, clicked or scrolled in it while it had focus.");
        }
    }

    #[test]
    fn each_kind_of_passive_use_is_told_apart() {
        let cases = [
            (Sample { recording: true, ..Sample::default() }, "No input reached it, but it is using the microphone."),
            (
                Sample { playing: true, ..windowed() },
                "No input reached it, but it is playing audio with a window on screen: likely watching or listening.",
            ),
            (
                Sample { playing: true, ..Sample::default() },
                "No window and no input, but it is playing audio: likely listening.",
            ),
            (
                Sample { focused: true, ..Sample::default() },
                "It has focus but received no typing or clicks: likely reading or watching.",
            ),
            (
                Sample { in_front: true, connections: 1, ..windowed() },
                "No focus or input, but it is on top and working (1 new connection): its content is probably changing \
                 in view.",
            ),
            (
                Sample { floating: true, connections: 2, ..windowed() },
                "No focus or input, but it is on top and working (2 new connections): its content is probably \
                 changing in view.",
            ),
        ];
        for (sample, reason) in cases {
            let standing = judged(vec![sample]);
            assert_eq!((standing.assessment, standing.reason.as_str()), (Assessment::PassiveUse, reason));
        }
    }

    #[test]
    fn the_microphone_outranks_audio_and_audio_outranks_mere_focus() {
        let both = judged(vec![Sample { recording: true, playing: true, focused: true, ..Sample::default() }]);
        assert!(both.reason.contains("microphone"));
        let playing = judged(vec![Sample { playing: true, focused: true, ..Sample::default() }]);
        assert!(playing.reason.contains("playing audio"));
    }

    #[test]
    fn work_out_of_view_is_background_with_or_without_a_window() {
        let behind = judged(vec![Sample { connections: 1, ..windowed() }]);
        assert_eq!(behind.assessment, Assessment::Background);
        assert_eq!(
            behind.reason,
            "Its window is behind others and no input reached it, but it is working (1 new connection)."
        );

        let windowless = judged(vec![busy(); 5]);
        assert_eq!(windowless.assessment, Assessment::Background);
        assert_eq!(
            windowless.reason,
            "It has no window on screen and no input reached it, but it is working (processor busy 5s)."
        );
    }

    #[test]
    fn working_takes_five_busy_seconds_or_any_connection() {
        assert_eq!(judged(vec![busy(); 4]).assessment, Assessment::Idle);
        assert_eq!(judged(vec![busy(); 5]).assessment, Assessment::Background);
        let mut samples = vec![busy(); 6];
        samples[0].connections = 3;
        assert!(judged(samples).reason.contains("(processor busy 6s and 3 new connections)"));
    }

    #[test]
    fn nothing_happening_is_idle_with_or_without_a_window() {
        let open = judged(vec![windowed()]);
        assert_eq!(open.assessment, Assessment::Idle);
        assert_eq!(open.reason, "Open on screen, but nothing is happening on any surface.");
        let running = judged(vec![Sample::default()]);
        assert_eq!(running.assessment, Assessment::Idle);
        assert_eq!(running.reason, "Running, with every surface quiet.");
    }

    #[test]
    fn user_facing_means_a_window_focus_or_sound() {
        assert!(!judged(vec![busy(); 9]).is_user_facing);
        for sample in [
            windowed(),
            Sample { focused: true, ..Sample::default() },
            Sample { playing: true, ..Sample::default() },
            Sample { recording: true, ..Sample::default() },
        ] {
            assert!(judged(vec![sample]).is_user_facing);
        }
    }

    #[test]
    fn huge_counts_from_the_host_are_added_without_overflowing() {
        let flood = Sample {
            focused: true,
            keys: u32::MAX,
            clicks: u32::MAX,
            scrolls: u32::MAX,
            connections: u32::MAX,
            ..Sample::default()
        };
        let standing = judged(vec![flood; 3]);
        assert_eq!(standing.assessment, Assessment::ActiveUse);
        assert!(leaf(&standing, "Network").detail.starts_with("4294967295 new connections"));
    }

    #[test]
    fn hidden_windows_are_flagged_in_the_singular_and_the_plural() {
        let one = judged(vec![Sample { hidden_windows: 1, ..Sample::default() }]);
        assert_eq!(
            one.flags,
            ["Has 1 window hidden from screen capture: screenshots and screen sharing will not show it."]
        );
        let two = judged(vec![Sample { hidden_windows: 2, ..Sample::default() }]);
        assert_eq!(
            two.flags,
            ["Has 2 windows hidden from screen capture: screenshots and screen sharing will not show them."]
        );
        let earlier = judged(vec![Sample { hidden_windows: 1, ..Sample::default() }, Sample::default()]);
        assert_eq!(earlier.flags, Vec::<String>::new(), "the flag describes what is hidden right now");
    }

    #[test]
    fn the_microphone_and_windowless_work_are_flagged() {
        let flags = |sample: Sample| judged(vec![sample]).flags;
        assert_eq!(flags(Sample { recording: true, ..Sample::default() }), ["Used the microphone in the last minute."]);
        assert_eq!(flags(Sample { connections: 1, ..Sample::default() }), ["Working with no window on screen."]);
        assert_eq!(flags(Sample { connections: 1, ..windowed() }), Vec::<String>::new());
        assert_eq!(flags(Sample { connections: 1, playing: true, ..Sample::default() }), Vec::<String>::new());
        assert_eq!(judged(vec![busy(); 4]).flags, Vec::<String>::new(), "not working yet");
    }

    #[test]
    fn a_reaction_is_passed_on_as_a_flag_and_recorded() {
        let standing = judge(&history_of(vec![Sample::default()]), Some("Reacts to your input: ...".into()), true);
        assert_eq!(standing.flags, ["Reacts to your input: ..."]);
        assert!(standing.reacts_to_input);
        assert!(!judged(vec![Sample::default()]).reacts_to_input);
    }

    #[test]
    fn there_are_always_the_same_six_leaves_and_quiet_ones_say_so() {
        let standing = judged(vec![Sample::default()]);
        let details: Vec<(&str, bool, &str)> =
            standing.leaves.iter().map(|leaf| (leaf.name.as_str(), leaf.active, leaf.detail.as_str())).collect();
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
    fn active_leaves_say_how_much() {
        let sample = Sample {
            focused: true,
            keys: 7,
            clicks: 2,
            scrolls: 1,
            cpu: 41.6,
            connections: 2,
            playing: true,
            recording: true,
            in_front: true,
            ..windowed()
        };
        let mut history = history_of(vec![sample.clone(), sample]);
        history.remember_destinations(&["a.example".to_string(), "b.example".to_string()]);
        let standing = judge(&history, None, true);
        let details: Vec<&str> = standing.leaves.iter().map(|leaf| leaf.detail.as_str()).collect();
        assert!(standing.leaves.iter().all(|leaf| leaf.active));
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
    fn the_display_leaf_says_where_the_windows_are() {
        let display = |samples: Vec<Sample>| leaf(&judged(samples), "Display").detail.clone();
        assert_eq!(
            display(vec![Sample { floating: true, windows: 2, ..Sample::default() }]),
            "2 windows, floating above other apps"
        );
        assert_eq!(display(vec![windowed()]), "1 window, behind other windows");
        assert_eq!(
            display(vec![Sample { hidden_windows: 1, in_front: true, ..windowed() }]),
            "1 window, in front; 1 hidden from screen capture"
        );
        assert_eq!(
            display(vec![windowed(), windowed(), Sample::default()]),
            "No window now (had one 2s of the last 3)"
        );
    }

    #[test]
    fn the_network_leaf_tells_no_connections_from_no_view() {
        let hidden = judge(&history_of(vec![Sample::default()]), None, false);
        assert_eq!(leaf(&hidden, "Network").detail, "Unknown: connections cannot be observed right now");
        let one = judged(vec![Sample { connections: 1, ..Sample::default() }]);
        assert_eq!(leaf(&one, "Network").detail, "1 new connection");
    }

    #[test]
    fn only_the_last_minute_counts() {
        let mut samples = vec![Sample { focused: true, keys: 5, ..Sample::default() }];
        samples.extend(vec![Sample::default(); 60]);
        assert_eq!(judged(samples).assessment, Assessment::Idle);
    }
}
