// SPDX-License-Identifier: AGPL-3.0-only
#![allow(clippy::unwrap_used, clippy::expect_used, reason = "a test that cannot go on fails there and then")]
#![cfg(not(windows))]
use adapter_windows::{
    WindowsAudioSource, WindowsCameraSource, WindowsEnvironmentSource, WindowsFocusSource, WindowsInputSource,
    WindowsNetworkFeed, WindowsProcessSource, WindowsWindowSource,
};
use sapiens_domain::Origin;
use sapiens_ports::driven::{
    AudioActivity, AudioSource, CameraSource, Connections, EnvironmentSource, Focus, FocusSource, InputSource,
    InputTotals, NetworkFeed, ProcessSource, WindowSource, WindowsThisSecond,
};

#[test]
fn until_its_reading_is_written_the_network_feed_says_it_is_not_receiving() {
    let mut feed = WindowsNetworkFeed::new();
    assert!(!feed.is_network_visible(), "the rules report this as a blind spot");
    assert_eq!(feed.drain(), Connections::default());
}

#[test]
fn on_another_system_the_environment_says_keyboard_focus_and_capture_exclusion_cannot_be_read() {
    let facts = WindowsEnvironmentSource::new().facts();
    assert!(!facts.can_read_keyboard_focus);
    assert!(!facts.can_read_whether_windows_hide_from_capture);
    assert_eq!(facts.display_count, 1);
    assert!(!facts.is_mirrored && !facts.is_virtual_machine);
}

#[test]
fn on_another_system_the_environment_says_input_is_not_counted_so_no_input_is_not_read_as_a_quiet_candidate() {
    let mut input = WindowsInputSource::new();
    assert_eq!(input.totals(), InputTotals::default());
    assert!(!WindowsEnvironmentSource::new().facts().can_count_input, "the rules report this as not covered");
}

#[test]
fn until_their_reading_is_written_sound_inputs_and_cameras_are_said_to_be_unreadable_and_none_is_invented() {
    let facts = WindowsEnvironmentSource::new().facts();
    assert!(!facts.can_read_sound_inputs, "the rules report this as not covered");
    assert!(!facts.can_read_cameras, "the rules report this as not covered");
    assert_eq!(WindowsCameraSource::new().cameras(), []);
    assert_eq!(WindowsAudioSource::new().activity().sound_inputs, []);
}

#[test]
fn on_another_system_nothing_is_invented_about_windows_processes_input_audio_or_focus() {
    let mut windows = WindowsWindowSource::new();
    assert_eq!(windows.windows(), WindowsThisSecond::default());

    let mut processes = WindowsProcessSource::new();
    processes.reset();
    assert_eq!(processes.cpu_by_app().len(), 0);
    assert_eq!(processes.origin_of("anything"), Origin::default(), "an origin that is not known");
    assert!(
        !processes.origin_of("anything").is_part_of_the_operating_system,
        "not known to be a part of the operating system, so the report lists it"
    );

    assert_eq!(WindowsInputSource::new().totals(), InputTotals::default());
    assert_eq!(WindowsAudioSource::new().activity(), AudioActivity::default());
    assert_eq!(WindowsFocusSource::new().focus(), Focus::default());
}
