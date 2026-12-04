// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::BTreeMap;

use super::focus;
use crate::environment::Environment;
use crate::listed::ai_tools::{is_bare_address, service_for_destination};
use crate::snapshot::{SecondSnapshot, WindowFact};

pub(super) const LEAST_PERCENT_OF_ONE_CORE_TO_BE_BUSY: f64 = 2.0;
const SHORTEST_USABLE_SIDE_POINTS: f64 = 40.0;
const SHORTEST_PROMINENT_SIDE_POINTS: f64 = 100.0;

#[derive(Debug, Clone, Default)]
pub(super) struct Sample {
    pub is_focused: bool,
    pub keys: u32,
    pub clicks: u32,
    pub scrolls: u32,
    pub usable_windows: u32,
    pub shown_windows: u32,
    pub on_screen_windows_hidden_from_capture: u32,
    pub off_screen_windows_hidden_from_capture: u32,
    pub is_in_front: bool,
    pub is_floating: bool,
    pub cpu: f64,
    pub connections: u32,
    pub ai_connections: u32,
    pub bare_address_connections: u32,
    pub is_playing: bool,
    pub is_using_microphone: bool,
}

impl Sample {
    pub fn is_busy(&self) -> bool {
        self.cpu >= LEAST_PERCENT_OF_ONE_CORE_TO_BE_BUSY
    }

    pub fn is_active(&self) -> bool {
        self.is_busy() || self.connections > 0
    }

    pub fn shows_any_activity(&self) -> bool {
        self.is_focused
            || self.usable_windows > 0
            || self.on_screen_windows_hidden_from_capture > 0
            || self.off_screen_windows_hidden_from_capture > 0
            || self.is_active()
            || self.is_playing
            || self.is_using_microphone
    }

    fn count_window(&mut self, window: &WindowFact, is_in_front_of_every_other: bool, is_hidden_from_capture: bool) {
        let is_transparent = window.alpha <= 0.0;
        if is_hidden_from_capture {
            self.on_screen_windows_hidden_from_capture += 1;
        } else if !is_transparent {
            self.shown_windows += 1;
        }
        if !is_usable(window) {
            return;
        }
        self.usable_windows += 1;
        if window.is_normal_level {
            self.is_in_front |= is_in_front_of_every_other;
        } else if window.width >= SHORTEST_PROMINENT_SIDE_POINTS && window.height >= SHORTEST_PROMINENT_SIDE_POINTS {
            self.is_floating = true;
        }
    }
}

pub(super) fn per_app(snapshot: &SecondSnapshot, environment: &Environment) -> BTreeMap<String, Sample> {
    let can_read_whether_windows_hide_from_capture = environment.can_read_whether_windows_hide_from_capture;
    let mut samples = Samples::new(can_read_whether_windows_hide_from_capture);

    for (app, percent) in snapshot.cpu_by_app.iter().filter(|(_, percent)| **percent > 0.0) {
        samples.update(app, |sample| sample.cpu = *percent);
    }
    for window in &snapshot.windows {
        samples.count_window(window);
    }
    if can_read_whether_windows_hide_from_capture {
        for app in &snapshot.apps_of_off_screen_windows_hidden_from_capture {
            samples.update(app, |sample| sample.off_screen_windows_hidden_from_capture += 1);
        }
    }
    if let Some(focused) = focus::app_in_focus(snapshot) {
        samples.update(focused, |sample| {
            sample.is_focused = true;
            sample.keys = snapshot.input.keys;
            sample.clicks = snapshot.input.clicks;
            sample.scrolls = snapshot.input.scrolls;
        });
    }
    for app in &snapshot.playing_apps {
        samples.update(app, |sample| sample.is_playing = true);
    }
    for app in &snapshot.microphone_apps {
        samples.update(app, |sample| sample.is_using_microphone = true);
    }
    for (app, burst) in &snapshot.connections {
        let named_destinations = count(&burst.destinations, |_| true);
        let connections = burst.count.max(named_destinations);
        if connections > 0 {
            samples.update(app, |sample| {
                sample.connections = connections;
                sample.ai_connections =
                    count(&burst.destinations, |destination| service_for_destination(destination).is_some());
                sample.bare_address_connections = count(&burst.destinations, is_bare_address);
            });
        }
    }
    samples.by_app
}

fn is_usable(window: &WindowFact) -> bool {
    window.alpha > 0.0 && window.width >= SHORTEST_USABLE_SIDE_POINTS && window.height >= SHORTEST_USABLE_SIDE_POINTS
}

struct Samples {
    by_app: BTreeMap<String, Sample>,
    is_front_window_found: bool,
    can_read_whether_windows_hide_from_capture: bool,
}

impl Samples {
    fn new(can_read_whether_windows_hide_from_capture: bool) -> Self {
        Samples { by_app: BTreeMap::new(), is_front_window_found: false, can_read_whether_windows_hide_from_capture }
    }

    fn count_window(&mut self, window: &WindowFact) {
        if window.app.is_empty() {
            return;
        }
        let is_in_front_of_every_other = !self.is_front_window_found && window.is_normal_level && is_usable(window);
        self.is_front_window_found |= is_in_front_of_every_other;
        let is_hidden_from_capture = self.can_read_whether_windows_hide_from_capture && window.is_hidden_from_capture;
        self.update(&window.app, |sample| {
            sample.count_window(window, is_in_front_of_every_other, is_hidden_from_capture);
        });
    }

    fn update(&mut self, app: &str, change: impl FnOnce(&mut Sample)) {
        if !app.is_empty() {
            change(self.by_app.entry(app.to_string()).or_default());
        }
    }
}

fn count(destinations: &[String], test: impl Fn(&str) -> bool) -> u32 {
    u32::try_from(destinations.iter().filter(|destination| test(destination)).count()).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::snapshot::{ConnectionBurst, InputCounts};

    fn window(width: f64, height: f64) -> WindowFact {
        WindowFact { app: "App".into(), width, height, ..WindowFact::default() }
    }

    fn counted(windows: &[WindowFact]) -> Sample {
        let mut samples = Samples::new(true);
        for window in windows {
            samples.count_window(window);
        }
        samples.by_app.remove("App").unwrap_or_default()
    }

    fn per_app_with_everything_in_view(snapshot: &SecondSnapshot) -> BTreeMap<String, Sample> {
        per_app(snapshot, &Environment::with_nothing_out_of_view())
    }

    #[test]
    fn windows_reported_hidden_from_capture_count_as_shown_when_capture_exclusion_cannot_be_read() {
        let snapshot = SecondSnapshot {
            windows: vec![
                WindowFact { is_hidden_from_capture: true, is_normal_level: false, ..window(480.0, 320.0) },
                WindowFact { is_hidden_from_capture: true, alpha: 0.0, ..window(5.0, 5.0) },
            ],
            apps_of_off_screen_windows_hidden_from_capture: vec!["App".into(), "Helper".into()],
            ..SecondSnapshot::quiet_with_the_network_in_view()
        };
        let unreadable = Environment {
            can_read_whether_windows_hide_from_capture: false,
            ..Environment::with_nothing_out_of_view()
        };
        let samples = per_app(&snapshot, &unreadable);
        let app = &samples["App"];
        assert_eq!((app.on_screen_windows_hidden_from_capture, app.off_screen_windows_hidden_from_capture), (0, 0));
        assert_eq!((app.shown_windows, app.usable_windows), (1, 1));
        assert!(app.is_floating);
        assert!(!samples.contains_key("Helper"), "a window known only by its hiding is not known at all");

        let readable = per_app_with_everything_in_view(&snapshot);
        assert_eq!(
            (
                readable["App"].on_screen_windows_hidden_from_capture,
                readable["App"].off_screen_windows_hidden_from_capture
            ),
            (2, 1)
        );
        assert_eq!(readable["Helper"].off_screen_windows_hidden_from_capture, 1);
    }

    #[test]
    fn busy_starts_at_the_threshold() {
        assert!(!Sample { cpu: 1.9, ..Sample::default() }.is_busy());
        assert!(Sample { cpu: 2.0, ..Sample::default() }.is_busy());
    }

    #[test]
    fn active_means_busy_or_connecting() {
        assert!(!Sample::default().is_active());
        assert!(Sample { cpu: 5.0, ..Sample::default() }.is_active());
        assert!(Sample { connections: 1, ..Sample::default() }.is_active());
    }

    #[test]
    fn any_single_surface_is_activity() {
        assert!(!Sample::default().shows_any_activity());
        let surfaces = [
            Sample { is_focused: true, ..Sample::default() },
            Sample { usable_windows: 1, ..Sample::default() },
            Sample { on_screen_windows_hidden_from_capture: 1, ..Sample::default() },
            Sample { off_screen_windows_hidden_from_capture: 1, ..Sample::default() },
            Sample { cpu: 2.0, ..Sample::default() },
            Sample { connections: 1, ..Sample::default() },
            Sample { is_playing: true, ..Sample::default() },
            Sample { is_using_microphone: true, ..Sample::default() },
        ];
        assert!(surfaces.iter().all(Sample::shows_any_activity));
    }

    #[test]
    fn a_window_is_usable_from_forty_points_on_both_sides() {
        assert_eq!(counted(&[window(40.0, 40.0)]).usable_windows, 1);
        assert_eq!(counted(&[window(39.0, 400.0)]).usable_windows, 0);
        assert_eq!(counted(&[window(400.0, 39.0)]).usable_windows, 0);
        assert_eq!(counted(&[window(39.0, 400.0)]).shown_windows, 1, "small, but there to be seen");
    }

    #[test]
    fn a_fully_transparent_window_is_neither_usable_nor_shown() {
        let sample = counted(&[WindowFact { alpha: 0.0, ..window(800.0, 600.0) }]);
        assert_eq!((sample.usable_windows, sample.shown_windows, sample.is_in_front), (0, 0, false));
    }

    #[test]
    fn a_window_hidden_from_capture_counts_at_any_size_and_opacity_and_is_never_shown() {
        let hidden = |width, alpha| WindowFact { is_hidden_from_capture: true, alpha, ..window(width, 300.0) };
        let sample = counted(&[hidden(5.0, 0.0), hidden(800.0, 1.0)]);
        assert_eq!(sample.on_screen_windows_hidden_from_capture, 2);
        assert_eq!(sample.shown_windows, 0);
        assert_eq!(sample.usable_windows, 1, "the large solid one is still something on screen");
    }

    #[test]
    fn only_the_first_normal_window_is_in_front() {
        let mut samples = Samples::new(true);
        for app in ["First", "Second"] {
            samples.count_window(&WindowFact { app: app.into(), ..window(800.0, 600.0) });
        }
        assert!(samples.by_app["First"].is_in_front && !samples.by_app["Second"].is_in_front);
    }

    #[test]
    fn a_floating_window_is_prominent_from_one_hundred_points_and_never_in_front() {
        let floating = |width, height| WindowFact { is_normal_level: false, ..window(width, height) };
        let large = counted(&[floating(100.0, 100.0)]);
        assert!(large.is_floating && !large.is_in_front);
        assert!(!counted(&[floating(99.0, 300.0)]).is_floating);
        assert!(!counted(&[floating(300.0, 99.0)]).is_floating);
    }

    #[test]
    fn input_goes_to_the_focused_app_only() {
        let samples = per_app_with_everything_in_view(&SecondSnapshot {
            windows: vec![WindowFact { app: "Notes".into(), ..window(800.0, 600.0) }],
            focused_app: Some("Editor".into()),
            input: InputCounts { keys: 4, clicks: 2, scrolls: 1 },
            ..SecondSnapshot::quiet_with_the_network_in_view()
        });
        let editor = &samples["Editor"];
        assert!(editor.is_focused);
        assert_eq!((editor.keys, editor.clicks, editor.scrolls), (4, 2, 1));
        assert_eq!(samples["Notes"].keys, 0);
    }

    #[test]
    fn entries_without_an_app_name_and_idle_processors_are_dropped() {
        let samples = per_app_with_everything_in_view(&SecondSnapshot {
            cpu_by_app: [(String::new(), 50.0), ("Idle".to_string(), 0.0), ("Busy".to_string(), 3.0)].into(),
            windows: vec![WindowFact { app: String::new(), ..window(800.0, 600.0) }],
            apps_of_off_screen_windows_hidden_from_capture: vec![String::new()],
            focused_app: Some(String::new()),
            playing_apps: vec![String::new()],
            microphone_apps: vec![String::new()],
            ..SecondSnapshot::quiet_with_the_network_in_view()
        });
        assert_eq!(samples.keys().collect::<Vec<_>>(), ["Busy"]);
    }

    #[test]
    fn connections_are_sorted_into_listed_services_and_bare_addresses() {
        let destinations = ["api.openai.com", "203.0.113.9", "example.org"].map(String::from).to_vec();
        let samples = per_app_with_everything_in_view(&SecondSnapshot {
            connections: [("App".to_string(), ConnectionBurst { count: 5, destinations })].into(),
            ..SecondSnapshot::quiet_with_the_network_in_view()
        });
        let app = &samples["App"];
        assert_eq!((app.connections, app.ai_connections, app.bare_address_connections), (5, 1, 1));
    }

    #[test]
    fn a_burst_is_at_least_as_large_as_its_named_destinations_and_an_empty_one_is_nothing() {
        let samples = per_app_with_everything_in_view(&SecondSnapshot {
            connections: [
                ("Named".to_string(), ConnectionBurst { count: 0, destinations: vec!["api.openai.com".into()] }),
                ("Ghost".to_string(), ConnectionBurst::default()),
            ]
            .into(),
            ..SecondSnapshot::quiet_with_the_network_in_view()
        });
        assert_eq!(samples["Named"].connections, 1);
        assert!(!samples.contains_key("Ghost"));
    }

    #[test]
    fn audio_and_off_screen_windows_hidden_from_capture_are_recorded() {
        let samples = per_app_with_everything_in_view(&SecondSnapshot {
            apps_of_off_screen_windows_hidden_from_capture: vec!["Helper".into(), "Helper".into()],
            playing_apps: vec!["Player".into()],
            microphone_apps: vec!["Call".into()],
            ..SecondSnapshot::quiet_with_the_network_in_view()
        });
        assert_eq!(samples["Helper"].off_screen_windows_hidden_from_capture, 2);
        assert!(samples["Player"].is_playing && !samples["Player"].is_using_microphone);
        assert!(samples["Call"].is_using_microphone && !samples["Call"].is_playing);
    }
}
