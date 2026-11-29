// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::BTreeMap;

use crate::blind_spot::BlindSpot;
use crate::observation_level::ObservationLevel;
use crate::snapshot::Environment;
use crate::wording::short_duration;

const NOT_OBSERVED_AT_THE_STANDARD_LEVEL: &str = "Not observed at the Standard level.";
const THE_RULES: &str = "The evidence rules";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Network,
    KeyboardFocus,
    WindowsHiddenFromCapture,
    MicrophoneDevices,
    Cameras,
    MoreDisplays,
    Mirroring,
    VirtualMachine,
}

#[derive(Debug, Default)]
pub(super) struct Coverage {
    is_network_left_out_by_the_level: bool,
    in_the_latest_second: Vec<Kind>,
    seconds_by_kind: BTreeMap<Kind, u32>,
    display_count_in_the_latest_second: u32,
    most_displays_at_once: u32,
}

impl Coverage {
    pub fn at(level: ObservationLevel) -> Self {
        Coverage { is_network_left_out_by_the_level: level == ObservationLevel::Standard, ..Self::default() }
    }

    pub fn restarted(&self) -> Self {
        Coverage { is_network_left_out_by_the_level: self.is_network_left_out_by_the_level, ..Self::default() }
    }

    pub fn record(&mut self, environment: &Environment, is_network_visible: bool) {
        let applies = [
            (Kind::Network, !is_network_visible),
            (Kind::KeyboardFocus, !environment.can_read_keyboard_focus),
            (Kind::WindowsHiddenFromCapture, !environment.can_read_whether_windows_hide_from_capture),
            (Kind::MicrophoneDevices, !environment.can_read_microphone_devices),
            (Kind::Cameras, !environment.can_read_cameras),
            (Kind::MoreDisplays, environment.display_count > 1),
            (Kind::Mirroring, environment.is_mirrored),
            (Kind::VirtualMachine, environment.is_virtual_machine),
        ];
        self.in_the_latest_second = applies.iter().filter(|(_, applies)| *applies).map(|(kind, _)| *kind).collect();
        for kind in &self.in_the_latest_second {
            let seconds = self.seconds_by_kind.entry(*kind).or_default();
            *seconds = seconds.saturating_add(1);
        }
        self.display_count_in_the_latest_second = environment.display_count;
        self.most_displays_at_once = self.most_displays_at_once.max(environment.display_count);
    }

    pub fn right_now(&self) -> Vec<BlindSpot> {
        self.in_the_latest_second.iter().map(|kind| self.as_it_stands(*kind)).collect()
    }

    pub fn over_the_session(&self, seconds_covered: u64) -> Vec<BlindSpot> {
        self.seconds_by_kind
            .iter()
            .map(|(kind, seconds)| {
                let how_long = if u64::from(*seconds) >= seconds_covered {
                    "throughout".to_string()
                } else {
                    format!("for {}", short_duration(*seconds))
                };
                self.as_it_was(*kind, &how_long)
            })
            .collect()
    }

    fn as_it_stands(&self, kind: Kind) -> BlindSpot {
        let displays = self.display_count_in_the_latest_second;
        let detail = match kind {
            Kind::Network if self.is_network_left_out_by_the_level => NOT_OBSERVED_AT_THE_STANDARD_LEVEL.to_string(),
            Kind::Network => {
                "Connections cannot be observed right now, so contact with AI services cannot be seen.".to_string()
            }
            Kind::KeyboardFocus => {
                "Permission to read keyboard focus is missing, so focus moving to a panel or overlay goes unseen."
                    .to_string()
            }
            Kind::WindowsHiddenFromCapture => {
                "Permission was not given, so whether a window hides from screen sharing cannot be read.".to_string()
            }
            Kind::MicrophoneDevices => "Cannot be read, so an input provided by a program goes unseen.".to_string(),
            Kind::Cameras => "Which cameras exist and whether one is in use cannot be read.".to_string(),
            Kind::MoreDisplays if is_one_more(displays) => "Connected. What it shows cannot be known.".to_string(),
            Kind::MoreDisplays => "Connected. What they show cannot be known.".to_string(),
            Kind::Mirroring => "The main display is being mirrored to another screen or device.".to_string(),
            Kind::VirtualMachine => {
                "Sapiens is running inside one, so programs on the host computer are out of view.".to_string()
            }
        };
        BlindSpot { what: name_of(kind, displays), detail }
    }

    fn as_it_was(&self, kind: Kind, how_long: &str) -> BlindSpot {
        let displays = self.most_displays_at_once;
        let detail = match kind {
            Kind::Network if self.is_network_left_out_by_the_level => NOT_OBSERVED_AT_THE_STANDARD_LEVEL.to_string(),
            Kind::Network => format!(
                "Connections could not be observed {how_long}, so contact with AI services in that time was not seen."
            ),
            Kind::KeyboardFocus => format!(
                "Keyboard focus could not be read {how_long}, so focus moving to a panel or overlay in that time \
                 went unseen."
            ),
            Kind::WindowsHiddenFromCapture => format!(
                "Permission was not given, so whether a window hid from screen sharing could not be read {how_long}."
            ),
            Kind::MicrophoneDevices => {
                format!("Could not be read {how_long}, so an input provided by a program in that time went unseen.")
            }
            Kind::Cameras => {
                format!("Which cameras exist and whether one was in use could not be read {how_long}.")
            }
            Kind::MoreDisplays if is_one_more(displays) => {
                format!("Connected {how_long}. What it showed is not known.")
            }
            Kind::MoreDisplays => format!("Connected {how_long}. What they showed is not known."),
            Kind::Mirroring => format!("The main display was mirrored to another screen or device {how_long}."),
            Kind::VirtualMachine => {
                format!("Sapiens ran inside one {how_long}, so programs on the host computer were out of view.")
            }
        };
        BlindSpot { what: name_of(kind, displays), detail }
    }
}

pub fn not_covered_by_the_machine(environment: &Environment) -> Vec<BlindSpot> {
    let with_permissions_given = Environment {
        can_read_keyboard_focus: true,
        can_read_whether_windows_hide_from_capture: true,
        ..environment.clone()
    };
    let is_network_visible = true;
    let mut coverage = Coverage::default();
    coverage.record(&with_permissions_given, is_network_visible);
    coverage.right_now()
}

pub(super) fn the_rules_restarted_right_now(seconds_before: u64) -> BlindSpot {
    BlindSpot {
        what: THE_RULES.to_string(),
        detail: format!(
            "{} What was seen before then will not be in the report.",
            restarted_into_the_session(seconds_before)
        ),
    }
}

pub(super) fn the_rules_restarted_over_the_session(seconds_before: u64) -> BlindSpot {
    BlindSpot {
        what: THE_RULES.to_string(),
        detail: format!(
            "{} What was seen before then is not in this report.",
            restarted_into_the_session(seconds_before)
        ),
    }
}

fn restarted_into_the_session(seconds_before: u64) -> String {
    format!(
        "Restarted after an error, {} into the session.",
        short_duration(u32::try_from(seconds_before).unwrap_or(u32::MAX))
    )
}

fn is_one_more(display_count: u32) -> bool {
    display_count == 2
}

fn name_of(kind: Kind, display_count: u32) -> String {
    match kind {
        Kind::Network => "Network connections".to_string(),
        Kind::KeyboardFocus => "Keyboard focus".to_string(),
        Kind::WindowsHiddenFromCapture => "Windows hidden from screen sharing".to_string(),
        Kind::MicrophoneDevices => "Where each app's sound input comes from".to_string(),
        Kind::Cameras => "Cameras".to_string(),
        Kind::MoreDisplays if is_one_more(display_count) => "A second display".to_string(),
        Kind::MoreDisplays => format!("{} more displays", display_count.saturating_sub(1)),
        Kind::Mirroring => "Display mirroring".to_string(),
        Kind::VirtualMachine => "A virtual machine".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn everything_in_view() -> Environment {
        Environment::with_nothing_out_of_view()
    }

    fn after(seconds: u32, environment: &Environment, is_network_visible: bool) -> Coverage {
        let mut coverage = Coverage::default();
        for _ in 0..seconds {
            coverage.record(environment, is_network_visible);
        }
        coverage
    }

    fn the_only(blind_spots: Vec<BlindSpot>) -> BlindSpot {
        assert_eq!(blind_spots.len(), 1, "{blind_spots:?}");
        blind_spots.into_iter().next().unwrap()
    }

    #[test]
    fn nothing_is_listed_when_everything_is_in_view() {
        let coverage = after(5, &everything_in_view(), true);
        assert_eq!(coverage.right_now(), []);
        assert_eq!(coverage.over_the_session(5), []);
    }

    #[test]
    fn each_blind_spot_is_named_in_a_few_words_and_explained_in_the_present_while_it_lasts() {
        let now = |environment: Environment, is_network_visible: bool| {
            let spot = the_only(after(1, &environment, is_network_visible).right_now());
            (spot.what, spot.detail)
        };
        let base = everything_in_view;
        assert_eq!(
            now(base(), false),
            (
                "Network connections".into(),
                "Connections cannot be observed right now, so contact with AI services cannot be seen.".into()
            )
        );
        assert_eq!(
            now(Environment { can_read_keyboard_focus: false, ..base() }, true),
            (
                "Keyboard focus".into(),
                "Permission to read keyboard focus is missing, so focus moving to a panel or overlay goes unseen."
                    .into()
            )
        );
        assert_eq!(
            now(Environment { can_read_whether_windows_hide_from_capture: false, ..base() }, true),
            (
                "Windows hidden from screen sharing".into(),
                "Permission was not given, so whether a window hides from screen sharing cannot be read.".into()
            )
        );
        assert_eq!(
            now(Environment { display_count: 2, ..base() }, true),
            ("A second display".into(), "Connected. What it shows cannot be known.".into())
        );
        assert_eq!(
            now(Environment { is_mirrored: true, ..base() }, true),
            ("Display mirroring".into(), "The main display is being mirrored to another screen or device.".into())
        );
        assert_eq!(
            now(Environment { is_virtual_machine: true, ..base() }, true),
            (
                "A virtual machine".into(),
                "Sapiens is running inside one, so programs on the host computer are out of view.".into()
            )
        );
    }

    #[test]
    fn microphone_devices_and_cameras_that_cannot_be_read_are_blind_spots_said_live_and_with_how_long_they_lasted() {
        let without_microphone_devices = Environment { can_read_microphone_devices: false, ..everything_in_view() };
        let live = the_only(after(1, &without_microphone_devices, true).right_now());
        assert_eq!(live.what, "Where each app's sound input comes from");
        assert_eq!(live.detail, "Cannot be read, so an input provided by a program goes unseen.");
        let without_cameras = Environment { can_read_cameras: false, ..everything_in_view() };
        let live = the_only(after(1, &without_cameras, true).right_now());
        assert_eq!(
            (live.what.as_str(), live.detail.as_str()),
            ("Cameras", "Which cameras exist and whether one is in use cannot be read.")
        );
        let mut coverage = after(90, &without_cameras, true);
        coverage.record(&everything_in_view(), true);
        assert_eq!(
            the_only(coverage.over_the_session(91)).detail,
            "Which cameras exist and whether one was in use could not be read for 1m 30s."
        );
    }

    #[test]
    fn a_single_display_or_none_reported_is_not_a_blind_spot() {
        assert_eq!(after(1, &Environment { display_count: 0, ..everything_in_view() }, true).right_now(), []);
        assert_eq!(after(1, &Environment { display_count: 1, ..everything_in_view() }, true).right_now(), []);
    }

    #[test]
    fn more_than_one_extra_display_is_counted() {
        let three = Environment { display_count: 3, ..everything_in_view() };
        let spot = the_only(after(1, &three, true).right_now());
        assert_eq!(spot.what, "2 more displays");
        assert_eq!(spot.detail, "Connected. What they show cannot be known.");
        let spot = the_only(after(1, &three, true).over_the_session(1));
        assert_eq!(spot.detail, "Connected throughout. What they showed is not known.");
    }

    #[test]
    fn a_blind_spot_that_has_passed_is_no_longer_listed_right_now_and_stays_in_the_session() {
        let mut coverage = after(90, &everything_in_view(), false);
        for _ in 0..30 {
            coverage.record(&everything_in_view(), true);
        }
        assert_eq!(coverage.right_now(), []);
        let spot = the_only(coverage.over_the_session(120));
        assert_eq!(spot.what, "Network connections");
        assert_eq!(
            spot.detail,
            "Connections could not be observed for 1m 30s, so contact with AI services in that time was not seen."
        );
    }

    #[test]
    fn a_blind_spot_that_lasted_every_second_is_described_as_throughout() {
        let two_displays = Environment { display_count: 2, ..everything_in_view() };
        let all_but_one_second = {
            let mut coverage = after(59, &two_displays, true);
            coverage.record(&everything_in_view(), true);
            coverage
        };
        assert_eq!(
            the_only(all_but_one_second.over_the_session(60)).detail,
            "Connected for 59s. What it showed is not known."
        );
        assert_eq!(
            the_only(after(60, &two_displays, true).over_the_session(60)).detail,
            "Connected throughout. What it showed is not known."
        );
    }

    #[test]
    fn over_the_session_each_blind_spot_is_told_in_the_past() {
        let everything_out_of_view = Environment {
            can_read_keyboard_focus: false,
            can_read_whether_windows_hide_from_capture: false,
            can_read_microphone_devices: false,
            can_read_cameras: false,
            display_count: 2,
            is_mirrored: true,
            is_virtual_machine: true,
        };
        let details: Vec<String> = after(10, &everything_out_of_view, false)
            .over_the_session(10)
            .into_iter()
            .map(|spot| format!("{}: {}", spot.what, spot.detail))
            .collect();
        assert_eq!(
            details,
            [
                "Network connections: Connections could not be observed throughout, so contact with AI services in \
                 that time was not seen.",
                "Keyboard focus: Keyboard focus could not be read throughout, so focus moving to a panel or overlay \
                 in that time went unseen.",
                "Windows hidden from screen sharing: Permission was not given, so whether a window hid from screen \
                 sharing could not be read throughout.",
                "Where each app's sound input comes from: Could not be read throughout, so an input provided by a \
                 program in that time went unseen.",
                "Cameras: Which cameras exist and whether one was in use could not be read throughout.",
                "A second display: Connected throughout. What it showed is not known.",
                "Display mirroring: The main display was mirrored to another screen or device throughout.",
                "A virtual machine: Sapiens ran inside one throughout, so programs on the host computer were out of \
                 view.",
            ]
        );
    }

    #[test]
    fn the_machine_leaves_uncovered_devices_it_cannot_read_its_displays_mirroring_and_a_virtual_machine_in_their_live_words(
    ) {
        let everything_out_of_view = Environment {
            can_read_keyboard_focus: false,
            can_read_whether_windows_hide_from_capture: false,
            can_read_microphone_devices: false,
            can_read_cameras: false,
            display_count: 3,
            is_mirrored: true,
            is_virtual_machine: true,
        };
        let spots: Vec<String> = not_covered_by_the_machine(&everything_out_of_view)
            .into_iter()
            .map(|spot| format!("{}: {}", spot.what, spot.detail))
            .collect();
        assert_eq!(
            spots,
            [
                "Where each app's sound input comes from: Cannot be read, so an input provided by a program goes \
                 unseen.",
                "Cameras: Which cameras exist and whether one is in use cannot be read.",
                "2 more displays: Connected. What they show cannot be known.",
                "Display mirroring: The main display is being mirrored to another screen or device.",
                "A virtual machine: Sapiens is running inside one, so programs on the host computer are out of view.",
            ]
        );
    }

    #[test]
    fn a_restart_of_the_rules_says_how_far_into_the_session_it_came_while_it_runs_and_in_the_report() {
        let live = the_rules_restarted_right_now(1100);
        assert_eq!(live.what, "The evidence rules");
        assert_eq!(
            live.detail,
            "Restarted after an error, 18m 20s into the session. What was seen before then will not be in the report."
        );
        let reported = the_rules_restarted_over_the_session(1100);
        assert_eq!(reported.what, "The evidence rules");
        assert_eq!(
            reported.detail,
            "Restarted after an error, 18m 20s into the session. What was seen before then is not in this report."
        );
    }

    #[test]
    fn at_the_standard_level_the_network_is_said_to_be_left_out_by_the_level_live_and_over_the_session() {
        let mut coverage = Coverage::at(ObservationLevel::Standard);
        for _ in 0..10 {
            coverage.record(&everything_in_view(), false);
        }
        let live = the_only(coverage.right_now());
        assert_eq!(
            (live.what.as_str(), live.detail.as_str()),
            ("Network connections", "Not observed at the Standard level.")
        );
        let over_the_session = the_only(coverage.over_the_session(10));
        assert_eq!(over_the_session, live);
    }

    #[test]
    fn a_restart_still_says_the_network_is_left_out_by_the_standard_level_and_forgets_what_was_seen() {
        let mut before = Coverage::at(ObservationLevel::Standard);
        before.record(&Environment { display_count: 2, ..everything_in_view() }, false);
        let mut after = before.restarted();
        assert_eq!(after.right_now(), []);
        after.record(&everything_in_view(), false);
        assert_eq!(the_only(after.right_now()).detail, "Not observed at the Standard level.");
    }

    #[test]
    fn at_the_full_level_a_network_out_of_view_is_a_loss_said_with_how_long_it_lasted() {
        let mut coverage = Coverage::at(ObservationLevel::Full);
        for _ in 0..10 {
            coverage.record(&everything_in_view(), false);
        }
        assert_eq!(
            the_only(coverage.over_the_session(10)).detail,
            "Connections could not be observed throughout, so contact with AI services in that time was not seen."
        );
    }

    #[test]
    fn the_machine_leaves_nothing_uncovered_when_only_permissions_are_missing() {
        let without_focus = Environment { can_read_keyboard_focus: false, ..everything_in_view() };
        let without_capture_exclusion =
            Environment { can_read_whether_windows_hide_from_capture: false, ..everything_in_view() };
        assert_eq!(not_covered_by_the_machine(&without_focus), []);
        assert_eq!(not_covered_by_the_machine(&without_capture_exclusion), []);
        assert_eq!(not_covered_by_the_machine(&everything_in_view()), []);
    }

    #[test]
    fn capture_exclusion_that_could_not_be_read_for_part_of_the_session_says_for_how_long() {
        let unreadable = Environment { can_read_whether_windows_hide_from_capture: false, ..everything_in_view() };
        let mut coverage = after(75, &unreadable, true);
        for _ in 0..45 {
            coverage.record(&everything_in_view(), true);
        }
        assert_eq!(coverage.right_now(), []);
        let spot = the_only(coverage.over_the_session(120));
        assert_eq!(spot.what, "Windows hidden from screen sharing");
        assert_eq!(
            spot.detail,
            "Permission was not given, so whether a window hid from screen sharing could not be read for 1m 15s."
        );
    }

    #[test]
    fn the_session_names_the_most_displays_that_were_connected_at_once() {
        let mut coverage = after(5, &Environment { display_count: 3, ..everything_in_view() }, true);
        coverage.record(&Environment { display_count: 2, ..everything_in_view() }, true);
        assert_eq!(the_only(coverage.right_now()).what, "A second display");
        assert_eq!(the_only(coverage.over_the_session(6)).what, "2 more displays");
    }
}
