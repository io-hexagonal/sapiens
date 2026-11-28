// SPDX-License-Identifier: AGPL-3.0-only

//! What each app did in one second.

use std::collections::BTreeMap;

use crate::signatures::{is_address, service_for_host};
use crate::snapshot::{SecondSnapshot, WindowFact};

/// Processor use (% of one core) above which an app counts as busy in a given second.
const BUSY_THRESHOLD: f64 = 2.0;
/// Windows smaller than this on either side are not counted as something to look at.
const USABLE_SIDE: f64 = 40.0;
/// A floating window has to be at least this large on both sides to count as prominent.
const PROMINENT_SIDE: f64 = 100.0;

/// Everything observed about one app in one second.
#[derive(Debug, Clone, Default)]
pub(super) struct Sample {
    pub focused: bool,
    pub keys: u32,
    pub clicks: u32,
    pub scrolls: u32,
    /// Windows of a usable size that are not fully transparent.
    pub windows: u32,
    /// Windows of any size that are on screen, not fully transparent, and open to capture.
    pub shown_windows: u32,
    /// Windows of any size or opacity that hide from capture and are on screen.
    pub hidden_windows: u32,
    /// Windows that hide from capture and are not on screen.
    pub hidden_off_screen: u32,
    pub in_front: bool,
    pub floating: bool,
    pub cpu: f64,
    pub connections: u32,
    /// Connections to a listed AI service.
    pub ai_connections: u32,
    /// Connections to a bare address, with no name to look up.
    pub address_connections: u32,
    pub playing: bool,
    pub recording: bool,
}

impl Sample {
    pub fn is_busy(&self) -> bool {
        self.cpu >= BUSY_THRESHOLD
    }

    /// Busy or opening connections: doing something, whether or not anyone is looking.
    pub fn is_active(&self) -> bool {
        self.is_busy() || self.connections > 0
    }

    pub fn has_evidence(&self) -> bool {
        self.focused
            || self.windows > 0
            || self.hidden_windows > 0
            || self.hidden_off_screen > 0
            || self.is_active()
            || self.playing
            || self.recording
    }

    fn count_window(&mut self, window: &WindowFact, is_in_front_of_every_other: bool) {
        let is_transparent = window.alpha <= 0.0;
        // Hiding from capture counts at any size and any opacity: a window does not have
        // to be large or solid to matter.
        if window.is_hidden_from_capture {
            self.hidden_windows += 1;
        } else if !is_transparent {
            self.shown_windows += 1;
        }
        if !is_usable(window) {
            return;
        }
        self.windows += 1;
        if window.is_normal_level {
            self.in_front |= is_in_front_of_every_other;
        } else if window.width >= PROMINENT_SIDE && window.height >= PROMINENT_SIDE {
            self.floating = true;
        }
    }
}

/// Sorts one second of observations by app. Entries with no app name are dropped.
pub(super) fn per_app(snapshot: &SecondSnapshot) -> BTreeMap<String, Sample> {
    let mut samples = Samples::default();

    for (app, percent) in snapshot.cpu_by_app.iter().filter(|(_, percent)| **percent > 0.0) {
        samples.update(app, |sample| sample.cpu = *percent);
    }
    for window in &snapshot.windows {
        samples.count_window(window);
    }
    for app in &snapshot.off_screen_hidden_apps {
        samples.update(app, |sample| sample.hidden_off_screen += 1);
    }
    // Keys, clicks and scrolls go to whichever app has focus.
    if let Some(focused) = &snapshot.focused_app {
        samples.update(focused, |sample| {
            sample.focused = true;
            sample.keys = snapshot.input.keys;
            sample.clicks = snapshot.input.clicks;
            sample.scrolls = snapshot.input.scrolls;
        });
    }
    for app in &snapshot.playing_apps {
        samples.update(app, |sample| sample.playing = true);
    }
    for app in &snapshot.recording_apps {
        samples.update(app, |sample| sample.recording = true);
    }
    for (app, burst) in &snapshot.connections {
        // A host that names destinations has seen at least that many connections, whatever it counted.
        let connections = burst.count.max(count(&burst.hosts, |_| true));
        if connections > 0 {
            samples.update(app, |sample| {
                sample.connections = connections;
                sample.ai_connections = count(&burst.hosts, |host| service_for_host(host).is_some());
                sample.address_connections = count(&burst.hosts, is_address);
            });
        }
    }
    samples.by_app
}

fn is_usable(window: &WindowFact) -> bool {
    window.alpha > 0.0 && window.width >= USABLE_SIDE && window.height >= USABLE_SIDE
}

#[derive(Default)]
struct Samples {
    by_app: BTreeMap<String, Sample>,
    is_front_window_found: bool,
}

impl Samples {
    /// Windows come front to back, so the first usable normal one is the one in front.
    fn count_window(&mut self, window: &WindowFact) {
        if window.app.is_empty() {
            return;
        }
        let is_in_front_of_every_other = !self.is_front_window_found && window.is_normal_level && is_usable(window);
        self.is_front_window_found |= is_in_front_of_every_other;
        self.update(&window.app, |sample| sample.count_window(window, is_in_front_of_every_other));
    }

    /// Changes the sample of a named app, creating it on first mention.
    fn update(&mut self, app: &str, change: impl FnOnce(&mut Sample)) {
        if !app.is_empty() {
            change(self.by_app.entry(app.to_string()).or_default());
        }
    }
}

fn count(hosts: &[String], test: impl Fn(&str) -> bool) -> u32 {
    u32::try_from(hosts.iter().filter(|host| test(host)).count()).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::snapshot::{ConnectionBurst, InputCounts};

    fn window(width: f64, height: f64) -> WindowFact {
        WindowFact { app: "App".into(), width, height, ..WindowFact::default() }
    }

    fn counted(windows: &[WindowFact]) -> Sample {
        let mut samples = Samples::default();
        for window in windows {
            samples.count_window(window);
        }
        samples.by_app.remove("App").unwrap_or_default()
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
    fn any_single_surface_is_evidence() {
        assert!(!Sample::default().has_evidence());
        let surfaces = [
            Sample { focused: true, ..Sample::default() },
            Sample { windows: 1, ..Sample::default() },
            Sample { hidden_windows: 1, ..Sample::default() },
            Sample { hidden_off_screen: 1, ..Sample::default() },
            Sample { cpu: 2.0, ..Sample::default() },
            Sample { connections: 1, ..Sample::default() },
            Sample { playing: true, ..Sample::default() },
            Sample { recording: true, ..Sample::default() },
        ];
        assert!(surfaces.iter().all(Sample::has_evidence));
    }

    #[test]
    fn a_window_is_usable_from_forty_points_on_both_sides() {
        assert_eq!(counted(&[window(40.0, 40.0)]).windows, 1);
        assert_eq!(counted(&[window(39.0, 400.0)]).windows, 0);
        assert_eq!(counted(&[window(400.0, 39.0)]).windows, 0);
        assert_eq!(counted(&[window(39.0, 400.0)]).shown_windows, 1, "small, but there to be seen");
    }

    #[test]
    fn a_fully_transparent_window_is_neither_usable_nor_shown() {
        let sample = counted(&[WindowFact { alpha: 0.0, ..window(800.0, 600.0) }]);
        assert_eq!((sample.windows, sample.shown_windows, sample.in_front), (0, 0, false));
    }

    #[test]
    fn a_window_hidden_from_capture_counts_at_any_size_and_opacity_and_is_never_shown() {
        let hidden = |width, alpha| WindowFact { is_hidden_from_capture: true, alpha, ..window(width, 300.0) };
        let sample = counted(&[hidden(5.0, 0.0), hidden(800.0, 1.0)]);
        assert_eq!(sample.hidden_windows, 2);
        assert_eq!(sample.shown_windows, 0);
        assert_eq!(sample.windows, 1, "the large solid one is still something on screen");
    }

    #[test]
    fn only_the_first_normal_window_is_in_front() {
        let mut samples = Samples::default();
        for app in ["First", "Second"] {
            samples.count_window(&WindowFact { app: app.into(), ..window(800.0, 600.0) });
        }
        assert!(samples.by_app["First"].in_front && !samples.by_app["Second"].in_front);
    }

    #[test]
    fn a_floating_window_is_prominent_from_one_hundred_points_and_never_in_front() {
        let floating = |width, height| WindowFact { is_normal_level: false, ..window(width, height) };
        let large = counted(&[floating(100.0, 100.0)]);
        assert!(large.floating && !large.in_front);
        assert!(!counted(&[floating(99.0, 300.0)]).floating);
        assert!(!counted(&[floating(300.0, 99.0)]).floating);
    }

    #[test]
    fn input_goes_to_the_focused_app_only() {
        let samples = per_app(&SecondSnapshot {
            windows: vec![WindowFact { app: "Notes".into(), ..window(800.0, 600.0) }],
            focused_app: Some("Editor".into()),
            input: InputCounts { keys: 4, clicks: 2, scrolls: 1 },
            ..SecondSnapshot::default()
        });
        let editor = &samples["Editor"];
        assert!(editor.focused);
        assert_eq!((editor.keys, editor.clicks, editor.scrolls), (4, 2, 1));
        assert_eq!(samples["Notes"].keys, 0);
    }

    #[test]
    fn entries_without_an_app_name_and_idle_processors_are_dropped() {
        let samples = per_app(&SecondSnapshot {
            cpu_by_app: [(String::new(), 50.0), ("Idle".to_string(), 0.0), ("Busy".to_string(), 3.0)].into(),
            windows: vec![WindowFact { app: String::new(), ..window(800.0, 600.0) }],
            off_screen_hidden_apps: vec![String::new()],
            focused_app: Some(String::new()),
            playing_apps: vec![String::new()],
            recording_apps: vec![String::new()],
            ..SecondSnapshot::default()
        });
        assert_eq!(samples.keys().collect::<Vec<_>>(), ["Busy"]);
    }

    #[test]
    fn connections_are_sorted_into_listed_services_and_bare_addresses() {
        let hosts = ["api.openai.com", "203.0.113.9", "example.org"].map(String::from).to_vec();
        let samples = per_app(&SecondSnapshot {
            connections: [("App".to_string(), ConnectionBurst { count: 5, hosts })].into(),
            ..SecondSnapshot::default()
        });
        let app = &samples["App"];
        assert_eq!((app.connections, app.ai_connections, app.address_connections), (5, 1, 1));
    }

    #[test]
    fn a_burst_is_at_least_as_large_as_its_named_destinations_and_an_empty_one_is_nothing() {
        let samples = per_app(&SecondSnapshot {
            connections: [
                ("Named".to_string(), ConnectionBurst { count: 0, hosts: vec!["api.openai.com".into()] }),
                ("Ghost".to_string(), ConnectionBurst::default()),
            ]
            .into(),
            ..SecondSnapshot::default()
        });
        assert_eq!(samples["Named"].connections, 1);
        assert!(!samples.contains_key("Ghost"));
    }

    #[test]
    fn audio_and_off_screen_hidden_windows_are_recorded() {
        let samples = per_app(&SecondSnapshot {
            off_screen_hidden_apps: vec!["Helper".into(), "Helper".into()],
            playing_apps: vec!["Player".into()],
            recording_apps: vec!["Call".into()],
            ..SecondSnapshot::default()
        });
        assert_eq!(samples["Helper"].hidden_off_screen, 2);
        assert!(samples["Player"].playing && !samples["Player"].recording);
        assert!(samples["Call"].recording && !samples["Call"].playing);
    }
}
