// SPDX-License-Identifier: AGPL-3.0-only

//! While an adapter cannot read Windows yet, it must say so in a way the rules can report.
//! When a reading is written, the matching test here is replaced by tests of the reading.

use adapter_windows::{
    WindowsAudioSource, WindowsEnvironmentSource, WindowsFocusSource, WindowsInputSource, WindowsNetworkFeed,
    WindowsProcessSource, WindowsWindowSource,
};
use sapiens_domain::Provenance;
use sapiens_ports::driven::{
    AudioActivity, AudioSource, EnvironmentSource, FocusSource, InputCounters, InputSource, NetworkFeed, ProcessSource,
    WindowSource,
};

#[test]
fn the_network_feed_says_it_is_not_receiving() {
    let mut feed = WindowsNetworkFeed::new();
    assert!(!feed.is_receiving(), "the rules report this as a blind spot");
    assert_eq!(feed.drain().len(), 0);
}

#[test]
fn the_environment_says_keyboard_focus_cannot_be_read() {
    let facts = WindowsEnvironmentSource::new().facts();
    assert!(!facts.can_read_keyboard_focus);
    assert_eq!(facts.display_count, 1);
    assert!(!facts.is_mirrored && !facts.is_virtual_machine);
}

#[test]
fn nothing_is_invented_about_windows_processes_input_audio_or_focus() {
    let mut windows = WindowsWindowSource::new();
    assert_eq!(windows.on_screen(), []);
    assert_eq!(windows.hidden_from_capture_off_screen(), []);

    let mut processes = WindowsProcessSource::new();
    processes.reset();
    assert_eq!(processes.cpu_by_app().len(), 0);
    assert_eq!(processes.app_of(4), None);
    assert_eq!(processes.bundled_apps(), Vec::<String>::new());
    assert_eq!(processes.provenance("anything"), Provenance::default(), "an origin that is not known");

    assert_eq!(WindowsInputSource::new().counters(), InputCounters::default());
    assert_eq!(WindowsAudioSource::new().activity(), AudioActivity::default());
    assert_eq!(WindowsFocusSource::new().focused_pid(), None);
}
