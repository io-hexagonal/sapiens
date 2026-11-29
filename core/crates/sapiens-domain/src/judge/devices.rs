// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::{BTreeMap, BTreeSet};

use crate::blind_spot::BlindSpot;
use crate::camera_and_microphone::{CameraAndMicrophone, DeviceLine, MicrophonesOfAnApp};
use crate::device_facts::{Camera, DeclaredDeviceKind, DeviceProvider, MicrophoneDevice};
use crate::listed_ai_tools::{device_program_named, DeviceProgramPurpose};
use crate::session_evidence::DevicesOverTheSession;
use crate::snapshot::{Environment, SecondSnapshot};
use crate::wording::short_duration;

pub(super) const SHORTEST_STATED_DEVICE_SECONDS: u32 = 10;

const WHAT_THE_DEVICE_DECLARES: &str = "This is what the device declares about itself.";
const WHAT_PROVIDES_SUCH_A_CAMERA_TOO: &str = "Phone-as-webcam apps, camera makers' own software, presenter and \
    background tools provide such a camera too; this does not show that the face was changed.";
const WHAT_USES_SUCH_A_SOUND_INPUT_TOO: &str = "Noise removal, mixers, audio-interface software and recording tools \
    use such a device too; this does not show that the voice was changed.";
const WHETHER_A_PROGRAM_PROVIDES_IT_IS_NOT_KNOWN: &str = "Whether a program provides it is not known.";
const WHAT_A_CAMERA_THAT_IS_OFF_READS_AS: &str = "A call with the camera off reads the same.";
const WHAT_A_MATCHED_NAME_DOES_NOT_SHOW: &str =
    "Matched by name. This does not show that it was applied to the call, or to anything.";

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum DeviceKind {
    ProvidedByAProgram { named: String },
    BuiltIn,
    External,
    Phone,
    Unknown,
}

impl DeviceKind {
    fn is_declared_by_the_device_alone(&self) -> bool {
        matches!(self, DeviceKind::External | DeviceKind::Phone)
    }
}

fn kind_of_camera(camera: &Camera) -> DeviceKind {
    let Some(provider) = &camera.provider else { return DeviceKind::Unknown };
    if !provider.is_part_of_the_operating_system {
        return DeviceKind::ProvidedByAProgram { named: name_to_state(camera.name.as_deref(), Some(provider)) };
    }
    match camera.declared_kind {
        DeclaredDeviceKind::BuiltIn => DeviceKind::BuiltIn,
        DeclaredDeviceKind::External => DeviceKind::External,
        DeclaredDeviceKind::Phone => DeviceKind::Phone,
        DeclaredDeviceKind::Software | DeclaredDeviceKind::Combined | DeclaredDeviceKind::Unknown => {
            DeviceKind::Unknown
        }
    }
}

fn kind_of_microphone(device: &MicrophoneDevice) -> DeviceKind {
    let is_provided_by_the_operating_system =
        device.provider.as_ref().is_some_and(|provider| provider.is_part_of_the_operating_system);
    match device.declared_kind {
        DeclaredDeviceKind::Software => {
            DeviceKind::ProvidedByAProgram { named: name_to_state(device.name.as_deref(), device.provider.as_ref()) }
        }
        DeclaredDeviceKind::BuiltIn if is_provided_by_the_operating_system => DeviceKind::BuiltIn,
        DeclaredDeviceKind::External => DeviceKind::External,
        DeclaredDeviceKind::Phone => DeviceKind::Phone,
        DeclaredDeviceKind::BuiltIn | DeclaredDeviceKind::Combined | DeclaredDeviceKind::Unknown => DeviceKind::Unknown,
    }
}

fn name_to_state(name: Option<&str>, provider: Option<&DeviceProvider>) -> String {
    let listed = name.and_then(device_program_named).map(|program| program.name);
    let maker = provider.and_then(|provider| provider.maker.as_deref()).filter(|maker| !maker.trim().is_empty());
    let identifier = provider.map(|provider| provider.identifier.as_str());
    match (listed, maker, maker.or(identifier)) {
        (Some(listed), Some(maker), _) => format!("{listed} ({maker})"),
        (Some(listed), None, _) => listed.to_string(),
        (None, _, Some(provider)) => format!("a device provided by {provider}"),
        (None, _, None) => "a device whose provider could not be read".to_string(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct SoundInput {
    kind: DeviceKind,
    is_part_of_a_combined_device: bool,
}

#[derive(Debug, Default)]
struct MicrophonesSeen {
    seconds_by_input: BTreeMap<SoundInput, u32>,
    inputs_seen_beside_another: BTreeSet<SoundInput>,
    seconds_listening_under_a_name_made_to_change_a_face_or_a_voice: u32,
}

#[derive(Debug, Default)]
pub(super) struct DevicesSeen {
    seconds_cameras_were_readable: u64,
    seconds_by_camera_in_use: BTreeMap<DeviceKind, u32>,
    seconds_any_camera_was_in_use: u32,
    seconds_the_built_in_camera_was_in_use_beside_one_provided_by_a_program: u32,
    microphones_by_app: BTreeMap<String, MicrophonesSeen>,
}

impl DevicesSeen {
    pub fn record(&mut self, snapshot: &SecondSnapshot, environment: &Environment) {
        if environment.can_read_cameras {
            self.record_cameras(&snapshot.cameras);
        }
        if environment.can_read_microphone_devices {
            self.record_microphone_devices(&snapshot.microphone_devices);
        }
        for app in &snapshot.microphone_apps {
            let is_named_to_change_a_face_or_a_voice = device_program_named(app)
                .is_some_and(|program| program.purpose == DeviceProgramPurpose::ChangesAFaceOrAVoice);
            if is_named_to_change_a_face_or_a_voice {
                add_one(
                    &mut self
                        .microphones_by_app
                        .entry(app.clone())
                        .or_default()
                        .seconds_listening_under_a_name_made_to_change_a_face_or_a_voice,
                );
            }
        }
    }

    fn record_cameras(&mut self, cameras: &[Camera]) {
        self.seconds_cameras_were_readable = self.seconds_cameras_were_readable.saturating_add(1);
        let in_use: BTreeSet<DeviceKind> =
            cameras.iter().filter(|camera| camera.is_in_use).map(kind_of_camera).collect();
        if !in_use.is_empty() {
            add_one(&mut self.seconds_any_camera_was_in_use);
        }
        let is_one_provided_by_a_program =
            in_use.iter().any(|kind| matches!(kind, DeviceKind::ProvidedByAProgram { .. }));
        if is_one_provided_by_a_program && in_use.contains(&DeviceKind::BuiltIn) {
            add_one(&mut self.seconds_the_built_in_camera_was_in_use_beside_one_provided_by_a_program);
        }
        for kind in in_use {
            add_one(self.seconds_by_camera_in_use.entry(kind).or_default());
        }
    }

    fn record_microphone_devices(&mut self, devices: &[MicrophoneDevice]) {
        let mut inputs_by_app: BTreeMap<&str, BTreeSet<SoundInput>> = BTreeMap::new();
        for device in devices.iter().filter(|device| !device.app.is_empty()) {
            inputs_by_app.entry(device.app.as_str()).or_default().insert(SoundInput {
                kind: kind_of_microphone(device),
                is_part_of_a_combined_device: device.is_part_of_a_combined_device,
            });
        }
        for (app, inputs) in inputs_by_app {
            let seen = self.microphones_by_app.entry(app.to_string()).or_default();
            if inputs.len() > 1 {
                seen.inputs_seen_beside_another.extend(inputs.iter().cloned());
            }
            for input in inputs {
                add_one(seen.seconds_by_input.entry(input).or_default());
            }
        }
    }

    pub fn over_the_session(
        &self,
        seconds_observed: u64,
        seconds_before_the_rules_restarted: Option<u64>,
    ) -> DevicesOverTheSession {
        let is_every_second_of_the_session_known = seconds_before_the_rules_restarted.is_none();
        let were_cameras_readable_in_every_second = is_every_second_of_the_session_known
            && seconds_observed > 0
            && self.seconds_cameras_were_readable == seconds_observed;
        let camera_and_microphone = CameraAndMicrophone {
            cameras: self.camera_lines(were_cameras_readable_in_every_second),
            microphones: self.microphones(),
        };
        DevicesOverTheSession { camera_and_microphone, not_covered: self.not_covered() }
    }

    fn camera_lines(&self, were_cameras_readable_in_every_second: bool) -> Vec<DeviceLine> {
        if self.seconds_any_camera_was_in_use == 0 && were_cameras_readable_in_every_second {
            return vec![DeviceLine::stating("No camera on this computer was in use at any time in the session")
                .noting(WHAT_A_CAMERA_THAT_IS_OFF_READS_AS)];
        }
        let mut lines: Vec<DeviceLine> = stated(&self.seconds_by_camera_in_use)
            .filter_map(|(kind, seconds)| Some(camera_line(kind)?.lasting(seconds)))
            .collect();
        let seconds_beside = self.seconds_the_built_in_camera_was_in_use_beside_one_provided_by_a_program;
        if seconds_beside >= SHORTEST_STATED_DEVICE_SECONDS {
            lines.push(
                DeviceLine::stating(
                    "The built-in camera was in use at the same time as a camera provided by a program. This fits a \
                     program that reads the real camera and passes it on, and it equally fits an app reading the \
                     built-in camera directly; which of the two it was is not known.",
                )
                .lasting(seconds_beside),
            );
        }
        lines
    }

    fn microphones(&self) -> Vec<MicrophonesOfAnApp> {
        self.microphones_by_app
            .iter()
            .map(|(app, seen)| MicrophonesOfAnApp { app: app.clone(), lines: seen.lines() })
            .filter(|microphones| !microphones.lines.is_empty())
            .collect()
    }

    fn not_covered(&self) -> Vec<BlindSpot> {
        let mut not_covered: Vec<BlindSpot> = Vec::new();
        if let Some(seconds) = stated(&self.seconds_by_camera_in_use).find_map(only_of_an_unknown_kind) {
            not_covered.push(BlindSpot {
                what: "A camera in use".to_string(),
                detail: format!(
                    "Who provides it could not be read for {}, so whether a program provides it is not known.",
                    short_duration(seconds)
                ),
            });
        }
        let longest_an_app_had_an_input_that_is_not_known = self
            .microphones_by_app
            .values()
            .flat_map(|seen| stated(&seen.seconds_by_input))
            .filter(|(input, _)| input.kind == DeviceKind::Unknown)
            .map(|(_, seconds)| seconds)
            .max();
        if let Some(seconds) = longest_an_app_had_an_input_that_is_not_known {
            not_covered.push(BlindSpot {
                what: "A sound input of an app".to_string(),
                detail: format!(
                    "What it is could not be read for {}, so whether a program provides it is not known.",
                    short_duration(seconds)
                ),
            });
        }
        let states_what_a_device_declares = stated(&self.seconds_by_camera_in_use)
            .any(|(kind, _)| kind.is_declared_by_the_device_alone())
            || self.microphones_by_app.values().any(|seen| {
                stated(&seen.seconds_by_input).any(|(input, _)| input.kind.is_declared_by_the_device_alone())
            });
        if states_what_a_device_declares {
            not_covered.push(BlindSpot {
                what: "Whether a device that declares itself hardware is hardware".to_string(),
                detail: "Sapiens reads what a device declares and who provides it.".to_string(),
            });
        }
        not_covered
    }
}

impl MicrophonesSeen {
    fn lines(&self) -> Vec<DeviceLine> {
        let of_inputs = stated(&self.seconds_by_input).map(|(input, seconds)| {
            let is_beside_another = self.inputs_seen_beside_another.contains(input);
            sound_input_line(input, is_beside_another).lasting(seconds)
        });
        let seconds_under_the_name = self.seconds_listening_under_a_name_made_to_change_a_face_or_a_voice;
        let of_the_name = (seconds_under_the_name >= SHORTEST_STATED_DEVICE_SECONDS).then(|| {
            DeviceLine::stating("Carried the name of a program made to change a face or a voice")
                .lasting(seconds_under_the_name)
                .noting(WHAT_A_MATCHED_NAME_DOES_NOT_SHOW)
        });
        of_inputs.chain(of_the_name).collect()
    }
}

fn camera_line(kind: &DeviceKind) -> Option<DeviceLine> {
    match kind {
        DeviceKind::ProvidedByAProgram { named } => Some(
            DeviceLine::stating(format!(
                "A camera provided by a program was in use on this computer during the session: {named}. Which app \
                 read it is not known."
            ))
            .noting(WHAT_PROVIDES_SUCH_A_CAMERA_TOO),
        ),
        DeviceKind::BuiltIn => Some(DeviceLine::stating("The built-in camera was in use on this computer")),
        DeviceKind::External => Some(
            DeviceLine::stating("A camera that declares itself external was in use on this computer")
                .noting(WHAT_THE_DEVICE_DECLARES),
        ),
        DeviceKind::Phone => Some(
            DeviceLine::stating("A camera that declares itself a phone was in use on this computer")
                .noting(WHAT_THE_DEVICE_DECLARES),
        ),
        DeviceKind::Unknown => None,
    }
}

fn sound_input_line(input: &SoundInput, is_beside_another: bool) -> DeviceLine {
    let through = if input.is_part_of_a_combined_device { ", through a combined device" } else { "" };
    match &input.kind {
        DeviceKind::ProvidedByAProgram { named } if is_beside_another => DeviceLine::stating(format!(
            "Had a sound input provided by a program, alongside another sound input{through}: {named}"
        ))
        .noting(WHAT_USES_SUCH_A_SOUND_INPUT_TOO),
        DeviceKind::ProvidedByAProgram { named } => {
            DeviceLine::stating(format!("Took its sound input from a device provided by a program{through}: {named}"))
                .noting(WHAT_USES_SUCH_A_SOUND_INPUT_TOO)
        }
        DeviceKind::BuiltIn => DeviceLine::stating(format!("Had the built-in microphone as a sound input{through}")),
        DeviceKind::External => {
            DeviceLine::stating(format!("Had a sound input that declares itself external{through}"))
                .noting(WHAT_THE_DEVICE_DECLARES)
        }
        DeviceKind::Phone => DeviceLine::stating(format!("Had a sound input that declares itself a phone{through}"))
            .noting(WHAT_THE_DEVICE_DECLARES),
        DeviceKind::Unknown => DeviceLine::stating(format!("Had a sound input whose kind could not be read{through}"))
            .noting(WHETHER_A_PROGRAM_PROVIDES_IT_IS_NOT_KNOWN),
    }
}

fn stated<Device>(seconds_by_device: &BTreeMap<Device, u32>) -> impl Iterator<Item = (&Device, u32)> {
    seconds_by_device
        .iter()
        .map(|(device, seconds)| (device, *seconds))
        .filter(|(_, seconds)| *seconds >= SHORTEST_STATED_DEVICE_SECONDS)
}

fn only_of_an_unknown_kind((kind, seconds): (&DeviceKind, u32)) -> Option<u32> {
    (*kind == DeviceKind::Unknown).then_some(seconds)
}

fn add_one(seconds: &mut u32) {
    *seconds = seconds.saturating_add(1);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apples(identifier: &str) -> DeviceProvider {
        DeviceProvider {
            identifier: identifier.into(),
            maker: Some("Apple Inc.".into()),
            is_part_of_the_operating_system: true,
        }
    }

    fn third_party(identifier: &str, maker: Option<&str>) -> DeviceProvider {
        DeviceProvider {
            identifier: identifier.into(),
            maker: maker.map(str::to_string),
            is_part_of_the_operating_system: false,
        }
    }

    fn camera(declared_kind: DeclaredDeviceKind, provider: impl Into<Option<DeviceProvider>>) -> Camera {
        Camera { declared_kind, provider: provider.into(), name: None, is_in_use: true }
    }

    fn built_in_camera() -> Camera {
        camera(DeclaredDeviceKind::BuiltIn, apples("com.apple.cmio.builtin"))
    }

    fn camera_of_a_program() -> Camera {
        Camera {
            name: Some("OBS".into()),
            ..camera(DeclaredDeviceKind::Software, third_party("com.obsproject.camera", Some("OBS Project")))
        }
    }

    fn input(
        app: &str,
        declared_kind: DeclaredDeviceKind,
        provider: impl Into<Option<DeviceProvider>>,
    ) -> MicrophoneDevice {
        MicrophoneDevice {
            app: app.into(),
            declared_kind,
            provider: provider.into(),
            name: None,
            is_part_of_a_combined_device: false,
        }
    }

    fn built_in_microphone(app: &str) -> MicrophoneDevice {
        input(app, DeclaredDeviceKind::BuiltIn, apples("com.apple.audio.builtin"))
    }

    fn software_microphone(app: &str) -> MicrophoneDevice {
        input(
            app,
            DeclaredDeviceKind::Software,
            third_party("audio.existential.BlackHole2ch", Some("Existential Audio Inc.")),
        )
    }

    fn second(cameras: Vec<Camera>, microphone_devices: Vec<MicrophoneDevice>) -> SecondSnapshot {
        let microphone_apps = microphone_devices.iter().map(|device| device.app.clone()).collect();
        SecondSnapshot {
            microphone_apps,
            microphone_devices,
            cameras,
            ..SecondSnapshot::quiet_with_the_network_in_view()
        }
    }

    fn after(seconds: u32, snapshot: &SecondSnapshot) -> DevicesSeen {
        let mut seen = DevicesSeen::default();
        watch(&mut seen, seconds, snapshot);
        seen
    }

    fn watch(seen: &mut DevicesSeen, seconds: u32, snapshot: &SecondSnapshot) {
        for _ in 0..seconds {
            seen.record(snapshot, &Environment::with_nothing_out_of_view());
        }
    }

    fn over(seen: &DevicesSeen, seconds: u64) -> DevicesOverTheSession {
        seen.over_the_session(seconds, None)
    }

    fn seen_and_measured(lines: &[DeviceLine]) -> Vec<(&str, Option<&str>)> {
        lines.iter().map(|line| (line.seen.as_str(), line.measure.as_deref())).collect()
    }

    #[test]
    fn the_built_in_camera_in_use_is_stated_plainly_with_how_long_and_nothing_is_left_uncovered() {
        let devices = over(&after(1802, &second(vec![built_in_camera()], vec![])), 1802);
        assert_eq!(
            devices.camera_and_microphone.cameras,
            [DeviceLine {
                seen: "The built-in camera was in use on this computer".into(),
                measure: Some("30m 02s".into()),
                note: None
            }]
        );
        assert_eq!(devices.not_covered, []);
    }

    #[test]
    fn a_camera_a_program_provides_is_stated_with_its_provider_and_with_what_reads_the_same() {
        let devices = over(&after(1862, &second(vec![camera_of_a_program()], vec![])), 1862);
        let line = &devices.camera_and_microphone.cameras[0];
        assert_eq!(
            line.seen,
            "A camera provided by a program was in use on this computer during the session: OBS (OBS Project). Which \
             app read it is not known."
        );
        assert_eq!(line.measure.as_deref(), Some("31m 02s"));
        assert_eq!(line.note.as_deref(), Some(WHAT_PROVIDES_SUCH_A_CAMERA_TOO));
        assert_eq!(devices.camera_and_microphone.cameras.len(), 1);
    }

    #[test]
    fn a_camera_is_provided_by_a_program_when_its_provider_is_not_the_operating_system_whatever_it_declares() {
        let declares_built_in =
            camera(DeclaredDeviceKind::BuiltIn, third_party("com.example.camera", Some("Example Ltd")));
        let devices = over(&after(10, &second(vec![declares_built_in], vec![])), 10);
        assert!(
            devices.camera_and_microphone.cameras[0].seen.contains("provided by a program")
                && devices.camera_and_microphone.cameras[0].seen.contains("a device provided by Example Ltd"),
            "{:?}",
            devices.camera_and_microphone.cameras
        );
    }

    #[test]
    fn the_name_of_a_device_is_written_only_when_the_rules_list_it_and_then_as_the_list_spells_it() {
        let provider = third_party("com.example.camera", Some("Example Ltd"));
        assert_eq!(name_to_state(Some("elgato camera hub"), Some(&provider)), "Elgato Camera Hub (Example Ltd)");
        assert_eq!(name_to_state(Some("Dana's iPhone Camera"), Some(&provider)), "a device provided by Example Ltd");
        assert_eq!(name_to_state(None, Some(&provider)), "a device provided by Example Ltd");
        let without_a_maker = third_party("com.example.camera", None);
        assert_eq!(name_to_state(None, Some(&without_a_maker)), "a device provided by com.example.camera");
        assert_eq!(name_to_state(Some("OBS"), Some(&without_a_maker)), "OBS");
        assert_eq!(name_to_state(Some("Dana's Microphone"), None), "a device whose provider could not be read");
    }

    #[test]
    fn the_built_in_camera_in_use_beside_one_a_program_provides_is_stated_as_fitting_both_readings() {
        let both = second(vec![camera_of_a_program(), built_in_camera()], vec![]);
        let mut seen = after(1858, &both);
        watch(&mut seen, 4, &second(vec![camera_of_a_program()], vec![]));
        let devices = over(&seen, 1862);
        let lines = seen_and_measured(&devices.camera_and_microphone.cameras);
        assert_eq!(lines.len(), 3, "{lines:?}");
        assert_eq!(lines[0].1, Some("31m 02s"));
        assert_eq!(lines[1], ("The built-in camera was in use on this computer", Some("30m 58s")));
        assert!(lines[2]
            .0
            .starts_with("The built-in camera was in use at the same time as a camera provided by a program."));
        assert!(lines[2].0.contains("equally fits an app reading the built-in camera directly"));
        assert_eq!(lines[2].1, Some("30m 58s"));
    }

    #[test]
    fn a_camera_is_stated_from_ten_seconds_in_use_and_not_one_below() {
        let nine = over(&after(SHORTEST_STATED_DEVICE_SECONDS - 1, &second(vec![camera_of_a_program()], vec![])), 9);
        assert_eq!(nine.camera_and_microphone.cameras, [], "neither a camera line nor that no camera was in use");
        let ten = over(&after(SHORTEST_STATED_DEVICE_SECONDS, &second(vec![camera_of_a_program()], vec![])), 10);
        assert_eq!(ten.camera_and_microphone.cameras.len(), 1);
    }

    #[test]
    fn a_camera_that_is_listed_and_not_in_use_is_not_a_camera_in_use() {
        let idle = Camera { is_in_use: false, ..camera_of_a_program() };
        let devices = over(&after(60, &second(vec![idle], vec![])), 60);
        assert_eq!(
            seen_and_measured(&devices.camera_and_microphone.cameras),
            [("No camera on this computer was in use at any time in the session", None)]
        );
    }

    #[test]
    fn that_no_camera_was_in_use_is_said_only_when_every_second_of_the_session_was_readable() {
        let nothing = second(vec![], vec![]);
        let devices = over(&after(60, &nothing), 60);
        assert_eq!(
            devices.camera_and_microphone.cameras,
            [DeviceLine {
                seen: "No camera on this computer was in use at any time in the session".into(),
                measure: None,
                note: Some("A call with the camera off reads the same.".into())
            }]
        );

        let mut unreadable_for_a_second = after(59, &nothing);
        let without_cameras = Environment { can_read_cameras: false, ..Environment::with_nothing_out_of_view() };
        unreadable_for_a_second.record(&nothing, &without_cameras);
        assert_eq!(over(&unreadable_for_a_second, 60).camera_and_microphone.cameras, []);

        assert_eq!(after(60, &nothing).over_the_session(60, Some(30)).camera_and_microphone.cameras, []);
        assert_eq!(over(&DevicesSeen::default(), 0).camera_and_microphone.cameras, []);
    }

    #[test]
    fn cameras_a_host_reports_while_it_says_it_cannot_read_them_are_not_counted() {
        let mut seen = DevicesSeen::default();
        let without_cameras = Environment { can_read_cameras: false, ..Environment::with_nothing_out_of_view() };
        for _ in 0..60 {
            seen.record(&second(vec![camera_of_a_program()], vec![]), &without_cameras);
        }
        assert!(over(&seen, 60).camera_and_microphone.states_nothing());
    }

    #[test]
    fn a_camera_whose_provider_could_not_be_read_is_not_covered_and_never_a_camera_of_either_kind() {
        let unknown = camera(DeclaredDeviceKind::External, None);
        let devices = over(&after(75, &second(vec![unknown], vec![])), 75);
        assert_eq!(devices.camera_and_microphone.cameras, []);
        assert_eq!(
            devices.not_covered,
            [BlindSpot {
                what: "A camera in use".into(),
                detail: "Who provides it could not be read for 1m 15s, so whether a program provides it is not known."
                    .into()
            }]
        );
    }

    #[test]
    fn a_camera_that_declares_itself_external_or_a_phone_is_printed_as_a_declaration_and_that_limit_is_listed() {
        let external = camera(DeclaredDeviceKind::External, apples("com.apple.cmio.usb"));
        let phone = camera(DeclaredDeviceKind::Phone, apples("com.apple.cmio.continuity"));
        let devices = over(&after(20, &second(vec![external, phone], vec![])), 20);
        assert_eq!(
            seen_and_measured(&devices.camera_and_microphone.cameras),
            [
                ("A camera that declares itself external was in use on this computer", Some("20s")),
                ("A camera that declares itself a phone was in use on this computer", Some("20s")),
            ]
        );
        assert!(devices
            .camera_and_microphone
            .cameras
            .iter()
            .all(|line| line.note.as_deref() == Some(WHAT_THE_DEVICE_DECLARES)));
        assert_eq!(
            devices.not_covered,
            [BlindSpot {
                what: "Whether a device that declares itself hardware is hardware".into(),
                detail: "Sapiens reads what a device declares and who provides it.".into()
            }]
        );
    }

    #[test]
    fn an_app_on_the_built_in_microphone_has_that_stated_plainly() {
        let devices = over(&after(1690, &second(vec![], vec![built_in_microphone("Meeting")])), 1690);
        assert_eq!(
            devices.camera_and_microphone.microphones,
            [MicrophonesOfAnApp {
                app: "Meeting".into(),
                lines: vec![DeviceLine {
                    seen: "Had the built-in microphone as a sound input".into(),
                    measure: Some("28m 10s".into()),
                    note: None
                }]
            }]
        );
        assert_eq!(devices.not_covered, []);
    }

    #[test]
    fn an_app_whose_only_sound_input_a_program_provides_has_that_stated_with_what_reads_the_same() {
        let devices = over(&after(1690, &second(vec![], vec![software_microphone("Meeting")])), 1690);
        assert_eq!(
            devices.camera_and_microphone.microphones[0].lines,
            [DeviceLine {
                seen: "Took its sound input from a device provided by a program: a device provided by Existential \
                       Audio Inc."
                    .into(),
                measure: Some("28m 10s".into()),
                note: Some(WHAT_USES_SUCH_A_SOUND_INPUT_TOO.into())
            }]
        );
    }

    #[test]
    fn a_sound_input_a_program_provides_beside_another_input_is_not_said_to_be_the_input_of_the_app() {
        let both = second(vec![], vec![software_microphone("Meeting"), built_in_microphone("Meeting")]);
        let devices = over(&after(30, &both), 30);
        assert_eq!(
            seen_and_measured(&devices.camera_and_microphone.microphones[0].lines),
            [
                (
                    "Had a sound input provided by a program, alongside another sound input: a device provided by \
                     Existential Audio Inc.",
                    Some("30s")
                ),
                ("Had the built-in microphone as a sound input", Some("30s")),
            ]
        );
    }

    #[test]
    fn the_parts_of_a_combined_device_are_stated_as_reached_through_one() {
        let part = |device: MicrophoneDevice| MicrophoneDevice { is_part_of_a_combined_device: true, ..device };
        let combined = second(vec![], vec![part(software_microphone("Meeting")), part(built_in_microphone("Meeting"))]);
        let devices = over(&after(30, &combined), 30);
        let lines = seen_and_measured(&devices.camera_and_microphone.microphones[0].lines);
        assert_eq!(
            lines[0].0,
            "Had a sound input provided by a program, alongside another sound input, through a combined device: a \
             device provided by Existential Audio Inc."
        );
        assert_eq!(lines[1].0, "Had the built-in microphone as a sound input, through a combined device");
    }

    #[test]
    fn a_sound_input_is_stated_from_ten_seconds_and_not_one_below() {
        let nine =
            over(&after(SHORTEST_STATED_DEVICE_SECONDS - 1, &second(vec![], vec![software_microphone("Meeting")])), 9);
        assert_eq!(nine.camera_and_microphone.microphones, []);
        let ten =
            over(&after(SHORTEST_STATED_DEVICE_SECONDS, &second(vec![], vec![software_microphone("Meeting")])), 10);
        assert_eq!(ten.camera_and_microphone.microphones.len(), 1);
    }

    #[test]
    fn a_sound_input_that_could_not_be_told_is_not_covered_and_never_stated_as_either_kind() {
        let combined_and_unresolved = input("Meeting", DeclaredDeviceKind::Combined, None);
        let built_in_by_another_driver =
            input("Recorder", DeclaredDeviceKind::BuiltIn, third_party("com.example.driver", Some("Example Ltd")));
        let devices = over(&after(40, &second(vec![], vec![combined_and_unresolved, built_in_by_another_driver])), 40);
        let microphones = &devices.camera_and_microphone.microphones;
        assert_eq!(
            microphones.iter().map(|of_an_app| of_an_app.app.as_str()).collect::<Vec<_>>(),
            ["Meeting", "Recorder"]
        );
        for of_an_app in microphones {
            assert_eq!(
                seen_and_measured(&of_an_app.lines),
                [("Had a sound input whose kind could not be read", Some("40s"))]
            );
        }
        assert_eq!(
            devices.camera_and_microphone.microphones[0].lines[0].note.as_deref(),
            Some("Whether a program provides it is not known.")
        );
        assert_eq!(
            devices.not_covered,
            [BlindSpot {
                what: "A sound input of an app".into(),
                detail: "What it is could not be read for 40s, so whether a program provides it is not known.".into()
            }],
            "what is not covered is shown to the person running Sapiens, so it names no app"
        );
    }

    #[test]
    fn sound_inputs_that_declare_themselves_external_or_a_phone_are_printed_as_declarations() {
        let external = input("Meeting", DeclaredDeviceKind::External, third_party("com.example.interface", None));
        let phone = input("Meeting", DeclaredDeviceKind::Phone, apples("com.apple.audio.continuity"));
        let devices = over(&after(15, &second(vec![], vec![external, phone])), 15);
        let lines = &devices.camera_and_microphone.microphones[0].lines;
        assert_eq!(
            seen_and_measured(lines),
            [
                ("Had a sound input that declares itself external", Some("15s")),
                ("Had a sound input that declares itself a phone", Some("15s")),
            ]
        );
        assert!(lines.iter().all(|line| line.note.as_deref() == Some(WHAT_THE_DEVICE_DECLARES)));
        assert_eq!(devices.not_covered.len(), 1);
    }

    #[test]
    fn microphone_devices_a_host_reports_while_it_says_it_cannot_read_them_are_not_counted() {
        let mut seen = DevicesSeen::default();
        let unreadable = Environment { can_read_microphone_devices: false, ..Environment::with_nothing_out_of_view() };
        for _ in 0..60 {
            seen.record(&second(vec![], vec![software_microphone("Meeting")]), &unreadable);
        }
        assert_eq!(over(&seen, 60).camera_and_microphone.microphones, []);
    }

    #[test]
    fn an_app_that_listens_under_a_name_made_to_change_a_face_or_a_voice_has_the_match_stated_as_a_match() {
        let listening = SecondSnapshot {
            microphone_apps: vec!["Voicemod".into(), "OBS".into()],
            ..SecondSnapshot::quiet_with_the_network_in_view()
        };
        let devices = over(&after(600, &listening), 600);
        assert_eq!(
            devices.camera_and_microphone.microphones,
            [MicrophonesOfAnApp {
                app: "Voicemod".into(),
                lines: vec![DeviceLine {
                    seen: "Carried the name of a program made to change a face or a voice".into(),
                    measure: Some("10m 00s".into()),
                    note: Some(
                        "Matched by name. This does not show that it was applied to the call, or to anything.".into()
                    )
                }]
            }]
        );
        assert_eq!(over(&after(9, &listening), 9).camera_and_microphone.microphones, []);
    }

    #[test]
    fn no_line_says_a_word_that_reads_as_an_accusation() {
        let everything = second(
            vec![camera_of_a_program(), built_in_camera(), camera(DeclaredDeviceKind::External, apples("usb"))],
            vec![software_microphone("Meeting"), built_in_microphone("Meeting"), software_microphone("Voicemod")],
        );
        let devices = over(&after(60, &everything), 60);
        let part = &devices.camera_and_microphone;
        let lines = part.cameras.iter().chain(part.microphones.iter().flat_map(|microphones| &microphones.lines));
        for line in lines {
            let said = format!("{} {}", line.seen, line.note.clone().unwrap_or_default()).to_lowercase();
            for word in ["deepfake", "fake", "detected", "virtual", "not hardware", "suspicious", "its microphone"] {
                assert!(!said.contains(word), "\"{word}\" in: {said}");
            }
        }
    }
}
