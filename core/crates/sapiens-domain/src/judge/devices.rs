// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::{BTreeMap, BTreeSet};

use crate::blind_spot::BlindSpot;
use crate::camera_and_microphone::{CameraAndMicrophone, DeviceLine, LinesOfAnApp};
use crate::device_facts::{Camera, DeclaredDeviceKind, DeviceProvider, SoundInput};
use crate::listed::face_and_voice_programs::is_named_as_a_program_made_to_change_a_face_or_a_voice;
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
const WHAT_PROVIDES_SUCH_A_CAMERA: &str = "Presenter tools and phone-as-webcam apps provide such a camera too.";
const WHAT_AN_APP_THAT_CANCELS_ECHO_LISTS: &str = "An app that cancels echo lists its sound output among its sound \
    inputs, so this does not show that it took sound in from this device.";
const WHAT_A_MATCHED_NAME_DOES_NOT_SHOW: &str =
    "Matched by name. This does not show that it was applied to the call, or to anything.";

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum DeviceKind {
    ProvidedByAProgram { by: String },
    BuiltIn,
    External,
    Phone,
    NotKnown(NotRead),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum NotRead {
    WhoProvidesIt,
    WhatKindItDeclares,
}

impl DeviceKind {
    fn is_declared_by_the_device_alone(&self) -> bool {
        matches!(self, DeviceKind::External | DeviceKind::Phone)
    }

    fn is_provided_by_a_program(&self) -> bool {
        matches!(self, DeviceKind::ProvidedByAProgram { .. })
    }
}

fn kind_of_camera(camera: &Camera) -> DeviceKind {
    let Some(provider) = &camera.provider else { return DeviceKind::NotKnown(NotRead::WhoProvidesIt) };
    if !provider.is_part_of_the_operating_system {
        return DeviceKind::ProvidedByAProgram { by: provider_to_state(Some(provider)) };
    }
    match camera.declared_kind {
        DeclaredDeviceKind::BuiltIn => DeviceKind::BuiltIn,
        DeclaredDeviceKind::External => DeviceKind::External,
        DeclaredDeviceKind::Phone => DeviceKind::Phone,
        DeclaredDeviceKind::Software | DeclaredDeviceKind::Combined | DeclaredDeviceKind::Unknown => {
            DeviceKind::NotKnown(NotRead::WhatKindItDeclares)
        }
    }
}

fn kind_of_sound_input(device: &SoundInput) -> DeviceKind {
    let is_provided_by_the_operating_system =
        device.provider.as_ref().is_some_and(|provider| provider.is_part_of_the_operating_system);
    match device.declared_kind {
        DeclaredDeviceKind::Software => {
            DeviceKind::ProvidedByAProgram { by: provider_to_state(device.provider.as_ref()) }
        }
        DeclaredDeviceKind::BuiltIn if is_provided_by_the_operating_system => DeviceKind::BuiltIn,
        DeclaredDeviceKind::External => DeviceKind::External,
        DeclaredDeviceKind::Phone => DeviceKind::Phone,
        DeclaredDeviceKind::BuiltIn | DeclaredDeviceKind::Combined | DeclaredDeviceKind::Unknown => {
            DeviceKind::NotKnown(NotRead::WhatKindItDeclares)
        }
    }
}

fn provider_to_state(provider: Option<&DeviceProvider>) -> String {
    let maker = provider.and_then(|provider| provider.maker.as_deref()).filter(|maker| !maker.trim().is_empty());
    let identifier = provider.map(|provider| provider.identifier.as_str());
    match maker.or(identifier) {
        Some(provider) => format!("a device provided by {provider}"),
        None => "a device whose provider could not be read".to_string(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum ListedAmongSoundInputs {
    AsASoundInput(DeviceKind),
    AsWhatMayOnlyBeASoundOutput(DeviceKind),
}

impl ListedAmongSoundInputs {
    fn kind(&self) -> &DeviceKind {
        match self {
            ListedAmongSoundInputs::AsASoundInput(kind) | ListedAmongSoundInputs::AsWhatMayOnlyBeASoundOutput(kind) => {
                kind
            }
        }
    }
}

fn listed_among_the_sound_inputs_of_an_app(devices: &[&SoundInput]) -> BTreeSet<ListedAmongSoundInputs> {
    if devices.is_empty() {
        return BTreeSet::from([ListedAmongSoundInputs::AsASoundInput(DeviceKind::NotKnown(
            NotRead::WhatKindItDeclares,
        ))]);
    }
    let is_beside_another = devices.len() > 1;
    devices
        .iter()
        .map(|device| match kind_of_sound_input(device) {
            kind @ DeviceKind::NotKnown(_) => ListedAmongSoundInputs::AsASoundInput(kind),
            kind if device.is_also_a_sound_output_of_the_app && is_beside_another => {
                ListedAmongSoundInputs::AsWhatMayOnlyBeASoundOutput(kind)
            }
            kind => ListedAmongSoundInputs::AsASoundInput(kind),
        })
        .collect()
}

#[derive(Debug, Default)]
struct SoundInputsSeen {
    seconds_by_input: BTreeMap<ListedAmongSoundInputs, u32>,
    inputs_seen_beside_another: BTreeSet<ListedAmongSoundInputs>,
}

#[derive(Debug, Default)]
pub(super) struct DevicesSeen {
    seconds_cameras_were_readable: u64,
    seconds_a_camera_was_listed: u32,
    seconds_by_camera_in_use: BTreeMap<DeviceKind, u32>,
    seconds_the_use_of_a_camera_provided_by_a_program_was_not_known: u32,
    seconds_the_use_of_another_camera_was_not_known: u32,
    seconds_any_camera_was_in_use: u32,
    seconds_the_built_in_camera_was_in_use_beside_one_provided_by_a_program: u32,
    sound_inputs_by_app: BTreeMap<String, SoundInputsSeen>,
    seconds_listening_by_app_named_as_made_to_change_a_face_or_a_voice: BTreeMap<String, u32>,
}

impl DevicesSeen {
    pub fn record(&mut self, snapshot: &SecondSnapshot, environment: &Environment) {
        if environment.can_read_cameras {
            self.record_cameras(&snapshot.cameras);
        }
        if environment.can_read_sound_inputs {
            self.record_sound_inputs(&snapshot.microphone_apps, &snapshot.sound_inputs);
        }
        for app in &snapshot.microphone_apps {
            if is_named_as_a_program_made_to_change_a_face_or_a_voice(app) {
                add_one(
                    self.seconds_listening_by_app_named_as_made_to_change_a_face_or_a_voice
                        .entry(app.clone())
                        .or_default(),
                );
            }
        }
    }

    fn record_cameras(&mut self, cameras: &[Camera]) {
        self.seconds_cameras_were_readable = self.seconds_cameras_were_readable.saturating_add(1);
        if !cameras.is_empty() {
            add_one(&mut self.seconds_a_camera_was_listed);
        }
        let of_unknown_use: Vec<DeviceKind> =
            cameras.iter().filter(|camera| camera.is_in_use.is_none()).map(kind_of_camera).collect();
        if of_unknown_use.iter().any(DeviceKind::is_provided_by_a_program) {
            add_one(&mut self.seconds_the_use_of_a_camera_provided_by_a_program_was_not_known);
        }
        if of_unknown_use.iter().any(|kind| !kind.is_provided_by_a_program()) {
            add_one(&mut self.seconds_the_use_of_another_camera_was_not_known);
        }
        let in_use: BTreeSet<DeviceKind> =
            cameras.iter().filter(|camera| camera.is_in_use == Some(true)).map(kind_of_camera).collect();
        if !in_use.is_empty() {
            add_one(&mut self.seconds_any_camera_was_in_use);
        }
        if in_use.iter().any(DeviceKind::is_provided_by_a_program) && in_use.contains(&DeviceKind::BuiltIn) {
            add_one(&mut self.seconds_the_built_in_camera_was_in_use_beside_one_provided_by_a_program);
        }
        for kind in in_use {
            add_one(self.seconds_by_camera_in_use.entry(kind).or_default());
        }
    }

    fn record_sound_inputs(&mut self, apps_using_the_microphone: &[String], devices: &[SoundInput]) {
        let mut devices_by_app: BTreeMap<&str, Vec<&SoundInput>> =
            apps_using_the_microphone.iter().map(|app| (app.as_str(), Vec::new())).collect();
        for device in devices {
            devices_by_app.entry(device.app.as_str()).or_default().push(device);
        }
        for (app, devices) in devices_by_app.into_iter().filter(|(app, _)| !app.is_empty()) {
            let inputs = listed_among_the_sound_inputs_of_an_app(&devices);
            let seen = self.sound_inputs_by_app.entry(app.to_string()).or_default();
            if devices.len() > 1 {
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
            sound_inputs: self.sound_inputs(),
            programs_by_name: self.programs_by_name(),
        };
        DevicesOverTheSession { camera_and_microphone, not_covered: self.not_covered() }
    }

    fn camera_lines(&self, were_cameras_readable_in_every_second: bool) -> Vec<DeviceLine> {
        let was_a_camera_seen_and_the_use_of_each_known = self.seconds_a_camera_was_listed > 0
            && self.seconds_the_use_of_a_camera_provided_by_a_program_was_not_known == 0
            && self.seconds_the_use_of_another_camera_was_not_known == 0;
        if self.seconds_any_camera_was_in_use == 0
            && were_cameras_readable_in_every_second
            && was_a_camera_seen_and_the_use_of_each_known
        {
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

    fn sound_inputs(&self) -> Vec<LinesOfAnApp> {
        self.sound_inputs_by_app
            .iter()
            .map(|(app, seen)| LinesOfAnApp { app: app.clone(), lines: seen.lines() })
            .filter(|sound_inputs| !sound_inputs.lines.is_empty())
            .collect()
    }

    fn programs_by_name(&self) -> Vec<LinesOfAnApp> {
        stated(&self.seconds_listening_by_app_named_as_made_to_change_a_face_or_a_voice)
            .map(|(app, seconds)| LinesOfAnApp {
                app: app.clone(),
                lines: vec![DeviceLine::stating(
                    "Used the microphone, and carries the name of a program made to change a face or a voice",
                )
                .lasting(seconds)
                .noting(WHAT_A_MATCHED_NAME_DOES_NOT_SHOW)],
            })
            .collect()
    }

    fn not_covered(&self) -> Vec<BlindSpot> {
        let mut not_covered: Vec<BlindSpot> = Vec::new();
        if self.seconds_cameras_were_readable > 0 && self.seconds_a_camera_was_listed == 0 {
            not_covered.push(BlindSpot {
                what: "Cameras".to_string(),
                detail: "No camera was listed, so whether one was in use is not known.".to_string(),
            });
        }
        let seconds_not_known = self.seconds_the_use_of_a_camera_provided_by_a_program_was_not_known;
        if seconds_not_known > 0 {
            not_covered.push(BlindSpot {
                what: "Whether a camera provided by a program was in use".to_string(),
                detail: format!(
                    "Could not be read for {}. {WHAT_PROVIDES_SUCH_A_CAMERA}",
                    short_duration(seconds_not_known)
                ),
            });
        }
        if self.seconds_the_use_of_another_camera_was_not_known > 0 {
            not_covered.push(BlindSpot {
                what: "Whether a camera was in use".to_string(),
                detail: format!(
                    "Could not be read for {}.",
                    short_duration(self.seconds_the_use_of_another_camera_was_not_known)
                ),
            });
        }
        for (kind, seconds) in stated(&self.seconds_by_camera_in_use) {
            let DeviceKind::NotKnown(not_read) = kind else { continue };
            let how_long = short_duration(seconds);
            let detail = match not_read {
                NotRead::WhoProvidesIt => format!(
                    "Who provides it could not be read for {how_long}, so whether a program provides it is not known."
                ),
                NotRead::WhatKindItDeclares => {
                    format!("What kind it declares could not be read for {how_long}. The operating system provides it.")
                }
            };
            not_covered.push(BlindSpot { what: "A camera in use".to_string(), detail });
        }
        let longest_an_app_had_an_input_that_is_not_known = self
            .sound_inputs_by_app
            .values()
            .flat_map(|seen| stated(&seen.seconds_by_input))
            .filter(|(input, _)| matches!(input.kind(), DeviceKind::NotKnown(_)))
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
            || self.sound_inputs_by_app.values().any(|seen| {
                stated(&seen.seconds_by_input).any(|(input, _)| input.kind().is_declared_by_the_device_alone())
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

impl SoundInputsSeen {
    fn lines(&self) -> Vec<DeviceLine> {
        stated(&self.seconds_by_input)
            .map(|(input, seconds)| {
                let line = match input {
                    ListedAmongSoundInputs::AsASoundInput(kind) => {
                        sound_input_line(kind, self.inputs_seen_beside_another.contains(input))
                    }
                    ListedAmongSoundInputs::AsWhatMayOnlyBeASoundOutput(kind) => {
                        line_of_what_may_only_be_a_sound_output(kind)
                    }
                };
                line.lasting(seconds)
            })
            .collect()
    }
}

fn camera_line(kind: &DeviceKind) -> Option<DeviceLine> {
    match kind {
        DeviceKind::ProvidedByAProgram { by } => Some(
            DeviceLine::stating(format!(
                "A camera provided by a program was in use on this computer during the session: {by}. Which app \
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
        DeviceKind::NotKnown(_) => None,
    }
}

fn sound_input_line(input: &DeviceKind, is_beside_another: bool) -> DeviceLine {
    match input {
        DeviceKind::ProvidedByAProgram { by } if is_beside_another => {
            DeviceLine::stating(format!("Had a sound input provided by a program, alongside another sound input: {by}"))
                .noting(WHAT_USES_SUCH_A_SOUND_INPUT_TOO)
        }
        DeviceKind::ProvidedByAProgram { by } => {
            DeviceLine::stating(format!("Took its sound input from a device provided by a program: {by}"))
                .noting(WHAT_USES_SUCH_A_SOUND_INPUT_TOO)
        }
        DeviceKind::BuiltIn => DeviceLine::stating("Had the built-in microphone as a sound input"),
        DeviceKind::External => {
            DeviceLine::stating("Had a sound input that declares itself external").noting(WHAT_THE_DEVICE_DECLARES)
        }
        DeviceKind::Phone => {
            DeviceLine::stating("Had a sound input that declares itself a phone").noting(WHAT_THE_DEVICE_DECLARES)
        }
        DeviceKind::NotKnown(_) => DeviceLine::stating("Had a sound input whose kind could not be read")
            .noting(WHETHER_A_PROGRAM_PROVIDES_IT_IS_NOT_KNOWN),
    }
}

fn line_of_what_may_only_be_a_sound_output(kind: &DeviceKind) -> DeviceLine {
    let (what, named) = match kind {
        DeviceKind::ProvidedByAProgram { by } => ("a device provided by a program", format!(": {by}")),
        DeviceKind::BuiltIn => ("a built-in device", String::new()),
        DeviceKind::External => ("a device that declares itself external", String::new()),
        DeviceKind::Phone => ("a device that declares itself a phone", String::new()),
        DeviceKind::NotKnown(_) => ("a device whose kind could not be read", String::new()),
    };
    DeviceLine::stating(format!(
        "Had {what} among the devices of its sound input, which was among those of its sound output too{named}"
    ))
    .noting(WHAT_AN_APP_THAT_CANCELS_ECHO_LISTS)
}

fn stated<Device>(seconds_by_device: &BTreeMap<Device, u32>) -> impl Iterator<Item = (&Device, u32)> {
    seconds_by_device
        .iter()
        .map(|(device, seconds)| (device, *seconds))
        .filter(|(_, seconds)| *seconds >= SHORTEST_STATED_DEVICE_SECONDS)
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
        Camera { declared_kind, provider: provider.into(), is_in_use: Some(true) }
    }

    fn built_in_camera() -> Camera {
        camera(DeclaredDeviceKind::BuiltIn, apples("com.apple.cmio.builtin"))
    }

    fn camera_of_a_program() -> Camera {
        camera(DeclaredDeviceKind::Software, third_party("com.obsproject.camera", Some("OBS Project")))
    }

    fn input(app: &str, declared_kind: DeclaredDeviceKind, provider: impl Into<Option<DeviceProvider>>) -> SoundInput {
        SoundInput {
            app: app.into(),
            declared_kind,
            provider: provider.into(),
            is_also_a_sound_output_of_the_app: false,
        }
    }

    fn built_in_microphone(app: &str) -> SoundInput {
        input(app, DeclaredDeviceKind::BuiltIn, apples("com.apple.audio.builtin"))
    }

    fn software_microphone(app: &str) -> SoundInput {
        input(
            app,
            DeclaredDeviceKind::Software,
            third_party("audio.existential.BlackHole2ch", Some("Existential Audio Inc.")),
        )
    }

    fn also_an_output(device: SoundInput) -> SoundInput {
        SoundInput { is_also_a_sound_output_of_the_app: true, ..device }
    }

    fn listening_with_no_sound_input_listed(apps: &[&str]) -> SecondSnapshot {
        SecondSnapshot {
            microphone_apps: apps.iter().map(ToString::to_string).collect(),
            cameras: vec![idle(built_in_camera())],
            ..SecondSnapshot::quiet_with_the_network_in_view()
        }
    }

    fn second(cameras: Vec<Camera>, sound_inputs: Vec<SoundInput>) -> SecondSnapshot {
        let microphone_apps = sound_inputs.iter().map(|device| device.app.clone()).collect();
        SecondSnapshot { microphone_apps, sound_inputs, cameras, ..SecondSnapshot::quiet_with_the_network_in_view() }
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
            "A camera provided by a program was in use on this computer during the session: a device provided by OBS Project. \
             Which app read it is not known."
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
    fn a_device_a_program_provides_is_stated_by_the_maker_of_its_provider_or_else_by_the_identifier() {
        let provider = third_party("com.example.camera", Some("Example Ltd"));
        assert_eq!(provider_to_state(Some(&provider)), "a device provided by Example Ltd");
        let without_a_maker = third_party("com.example.camera", None);
        assert_eq!(provider_to_state(Some(&without_a_maker)), "a device provided by com.example.camera");
        let with_a_blank_maker = third_party("com.example.camera", Some(" "));
        assert_eq!(provider_to_state(Some(&with_a_blank_maker)), "a device provided by com.example.camera");
        assert_eq!(provider_to_state(None), "a device whose provider could not be read");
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
        let devices = over(&after(60, &second(vec![idle(camera_of_a_program())], vec![])), 60);
        assert_eq!(seen_and_measured(&devices.camera_and_microphone.cameras), [(THAT_NO_CAMERA_WAS_IN_USE, None)]);
    }

    fn idle(camera: Camera) -> Camera {
        Camera { is_in_use: Some(false), ..camera }
    }

    fn of_unknown_use(camera: Camera) -> Camera {
        Camera { is_in_use: None, ..camera }
    }

    const THAT_NO_CAMERA_WAS_IN_USE: &str = "No camera on this computer was in use at any time in the session";

    #[test]
    fn that_no_camera_was_in_use_is_said_only_when_every_second_of_the_session_was_readable() {
        let idle_camera = second(vec![idle(built_in_camera())], vec![]);
        let devices = over(&after(60, &idle_camera), 60);
        assert_eq!(
            devices.camera_and_microphone.cameras,
            [DeviceLine {
                seen: THAT_NO_CAMERA_WAS_IN_USE.into(),
                measure: None,
                note: Some("A call with the camera off reads the same.".into())
            }]
        );
        assert_eq!(devices.not_covered, []);

        let mut unreadable_for_a_second = after(59, &idle_camera);
        let without_cameras = Environment { can_read_cameras: false, ..Environment::with_nothing_out_of_view() };
        unreadable_for_a_second.record(&idle_camera, &without_cameras);
        assert_eq!(over(&unreadable_for_a_second, 60).camera_and_microphone.cameras, []);

        assert_eq!(after(60, &idle_camera).over_the_session(60, Some(30)).camera_and_microphone.cameras, []);
        assert_eq!(over(&DevicesSeen::default(), 0).camera_and_microphone.cameras, []);
    }

    #[test]
    fn that_no_camera_was_in_use_is_not_said_of_a_session_in_which_no_camera_was_ever_listed() {
        let devices = over(&after(60, &second(vec![], vec![])), 60);
        assert_eq!(devices.camera_and_microphone.cameras, [], "an empty list every second has shown no camera idle");
        assert_eq!(
            devices.not_covered,
            [BlindSpot {
                what: "Cameras".into(),
                detail: "No camera was listed, so whether one was in use is not known.".into()
            }]
        );

        let mut listed_for_one_second = after(59, &second(vec![], vec![]));
        watch(&mut listed_for_one_second, 1, &second(vec![idle(built_in_camera())], vec![]));
        let devices = over(&listed_for_one_second, 60);
        assert_eq!(seen_and_measured(&devices.camera_and_microphone.cameras), [(THAT_NO_CAMERA_WAS_IN_USE, None)]);
        assert_eq!(devices.not_covered, []);

        assert_eq!(over(&DevicesSeen::default(), 0).not_covered, [], "nothing was read, which coverage says itself");
    }

    #[test]
    fn a_camera_a_program_provides_whose_use_is_not_known_is_never_in_use_and_keeps_the_built_in_one_stated() {
        let both = second(vec![of_unknown_use(camera_of_a_program()), built_in_camera()], vec![]);
        let devices = over(&after(75, &both), 75);
        assert_eq!(
            seen_and_measured(&devices.camera_and_microphone.cameras),
            [("The built-in camera was in use on this computer", Some("1m 15s"))]
        );
        assert_eq!(
            devices.not_covered,
            [BlindSpot {
                what: "Whether a camera provided by a program was in use".into(),
                detail: "Could not be read for 1m 15s. Presenter tools and phone-as-webcam apps provide such a camera \
                         too."
                    .into()
            }]
        );
    }

    #[test]
    fn that_no_camera_was_in_use_is_not_said_when_the_use_of_one_was_not_known_for_a_single_second() {
        let idle_camera = second(vec![idle(built_in_camera())], vec![]);
        let mut seen = after(59, &idle_camera);
        watch(&mut seen, 1, &second(vec![idle(built_in_camera()), of_unknown_use(camera_of_a_program())], vec![]));
        let devices = over(&seen, 60);
        assert_eq!(devices.camera_and_microphone.cameras, []);
        assert_eq!(
            devices.not_covered.iter().map(|spot| (spot.what.as_str(), spot.detail.as_str())).collect::<Vec<_>>(),
            [(
                "Whether a camera provided by a program was in use",
                "Could not be read for 1s. Presenter tools and phone-as-webcam apps provide such a camera too."
            )]
        );

        let unknown_of_another_kind = second(vec![of_unknown_use(built_in_camera())], vec![]);
        let devices = over(&after(40, &unknown_of_another_kind), 40);
        assert_eq!(devices.camera_and_microphone.cameras, []);
        assert_eq!(
            devices.not_covered,
            [BlindSpot { what: "Whether a camera was in use".into(), detail: "Could not be read for 40s.".into() }]
        );
    }

    #[test]
    fn cameras_a_host_reports_while_it_says_it_cannot_read_them_are_not_counted() {
        let mut seen = DevicesSeen::default();
        let without_cameras = Environment { can_read_cameras: false, ..Environment::with_nothing_out_of_view() };
        for _ in 0..60 {
            seen.record(&second(vec![camera_of_a_program()], vec![]), &without_cameras);
        }
        let devices = over(&seen, 60);
        assert!(devices.camera_and_microphone.states_nothing());
        assert_eq!(devices.not_covered, []);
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
    fn a_camera_the_operating_system_provides_that_declares_no_known_kind_has_its_kind_listed_as_unread() {
        for declared in [DeclaredDeviceKind::Unknown, DeclaredDeviceKind::Software, DeclaredDeviceKind::Combined] {
            let of_no_known_kind = camera(declared, apples("com.apple.cmio.continuity"));
            assert_eq!(kind_of_camera(&of_no_known_kind), DeviceKind::NotKnown(NotRead::WhatKindItDeclares));
            let devices = over(&after(75, &second(vec![of_no_known_kind], vec![])), 75);
            assert_eq!(devices.camera_and_microphone.cameras, []);
            assert_eq!(
                devices.not_covered,
                [BlindSpot {
                    what: "A camera in use".into(),
                    detail: "What kind it declares could not be read for 1m 15s. The operating system provides it."
                        .into()
                }]
            );
        }
        assert_eq!(
            kind_of_camera(&camera(DeclaredDeviceKind::Unknown, None)),
            DeviceKind::NotKnown(NotRead::WhoProvidesIt)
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
        let on_the_built_in_devices = second(vec![idle(built_in_camera())], vec![built_in_microphone("Meeting")]);
        let devices = over(&after(1690, &on_the_built_in_devices), 1690);
        assert_eq!(
            devices.camera_and_microphone.sound_inputs,
            [LinesOfAnApp {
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
            devices.camera_and_microphone.sound_inputs[0].lines,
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
            seen_and_measured(&devices.camera_and_microphone.sound_inputs[0].lines),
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
    fn a_sound_input_is_stated_from_ten_seconds_and_not_one_below() {
        let nine =
            over(&after(SHORTEST_STATED_DEVICE_SECONDS - 1, &second(vec![], vec![software_microphone("Meeting")])), 9);
        assert_eq!(nine.camera_and_microphone.sound_inputs, []);
        let ten =
            over(&after(SHORTEST_STATED_DEVICE_SECONDS, &second(vec![], vec![software_microphone("Meeting")])), 10);
        assert_eq!(ten.camera_and_microphone.sound_inputs.len(), 1);
    }

    #[test]
    fn a_sound_input_that_could_not_be_told_is_not_covered_and_never_stated_as_either_kind() {
        let combined_and_unresolved = input("Meeting", DeclaredDeviceKind::Combined, None);
        let built_in_by_another_driver =
            input("Recorder", DeclaredDeviceKind::BuiltIn, third_party("com.example.driver", Some("Example Ltd")));
        let devices = over(
            &after(
                40,
                &second(vec![idle(built_in_camera())], vec![combined_and_unresolved, built_in_by_another_driver]),
            ),
            40,
        );
        let sound_inputs = &devices.camera_and_microphone.sound_inputs;
        assert_eq!(
            sound_inputs.iter().map(|of_an_app| of_an_app.app.as_str()).collect::<Vec<_>>(),
            ["Meeting", "Recorder"]
        );
        for of_an_app in sound_inputs {
            assert_eq!(
                seen_and_measured(&of_an_app.lines),
                [("Had a sound input whose kind could not be read", Some("40s"))]
            );
        }
        assert_eq!(
            devices.camera_and_microphone.sound_inputs[0].lines[0].note.as_deref(),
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
        let devices = over(&after(15, &second(vec![idle(built_in_camera())], vec![external, phone])), 15);
        let lines = &devices.camera_and_microphone.sound_inputs[0].lines;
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
    fn sound_inputs_a_host_reports_while_it_says_it_cannot_read_them_are_not_counted() {
        let mut seen = DevicesSeen::default();
        let unreadable = Environment { can_read_sound_inputs: false, ..Environment::with_nothing_out_of_view() };
        for _ in 0..60 {
            seen.record(&second(vec![], vec![software_microphone("Meeting")]), &unreadable);
        }
        assert_eq!(over(&seen, 60).camera_and_microphone.sound_inputs, []);
    }

    #[test]
    fn an_output_an_app_that_cancels_echo_lists_among_its_inputs_is_not_stated_as_a_sound_input_of_the_app() {
        let on_the_microphone_playing_into_a_device_of_a_program =
            second(vec![], vec![built_in_microphone("Meeting"), also_an_output(software_microphone("Meeting"))]);
        let devices = over(&after(30, &on_the_microphone_playing_into_a_device_of_a_program), 30);
        let lines = &devices.camera_and_microphone.sound_inputs[0].lines;
        assert_eq!(
            seen_and_measured(lines),
            [
                ("Had the built-in microphone as a sound input", Some("30s")),
                (
                    "Had a device provided by a program among the devices of its sound input, which was among those \
                     of its sound output too: a device provided by Existential Audio Inc.",
                    Some("30s")
                ),
            ]
        );
        assert_eq!(
            lines[1].note.as_deref(),
            Some(
                "An app that cancels echo lists its sound output among its sound inputs, so this does not show that \
                 it took sound in from this device."
            )
        );
        assert!(lines.iter().all(|line| !line.seen.contains("Had a sound input provided by a program")));
    }

    #[test]
    fn a_device_that_is_an_output_too_and_the_only_one_listed_is_the_sound_input_of_the_app() {
        let only = second(vec![], vec![also_an_output(software_microphone("Meeting"))]);
        let devices = over(&after(30, &only), 30);
        assert_eq!(
            seen_and_measured(&devices.camera_and_microphone.sound_inputs[0].lines),
            [(
                "Took its sound input from a device provided by a program: a device provided by Existential Audio \
                 Inc.",
                Some("30s")
            )]
        );
    }

    #[test]
    fn a_headset_an_app_plays_into_beside_another_input_is_stated_as_what_may_only_be_its_output() {
        let headset =
            also_an_output(input("Meeting", DeclaredDeviceKind::External, third_party("com.example.headset", None)));
        let devices = over(&after(20, &second(vec![], vec![built_in_microphone("Meeting"), headset])), 20);
        let lines = &devices.camera_and_microphone.sound_inputs[0].lines;
        assert_eq!(
            lines[1].seen,
            "Had a device that declares itself external among the devices of its sound input, which was among those \
             of its sound output too"
        );
        assert!(devices
            .not_covered
            .iter()
            .any(|spot| spot.what == "Whether a device that declares itself hardware is hardware"));
    }

    #[test]
    fn an_app_that_listens_with_no_sound_input_listed_has_one_of_a_kind_that_could_not_be_read_from_ten_seconds() {
        let listening = listening_with_no_sound_input_listed(&["Meeting"]);
        let nine = over(&after(SHORTEST_STATED_DEVICE_SECONDS - 1, &listening), 9);
        assert_eq!(
            nine.camera_and_microphone.sound_inputs,
            [],
            "a change of device leaves the list empty for a moment"
        );
        assert_eq!(nine.not_covered, []);

        let devices = over(&after(40, &listening), 40);
        assert_eq!(
            devices.camera_and_microphone.sound_inputs,
            [LinesOfAnApp {
                app: "Meeting".into(),
                lines: vec![DeviceLine {
                    seen: "Had a sound input whose kind could not be read".into(),
                    measure: Some("40s".into()),
                    note: Some("Whether a program provides it is not known.".into())
                }]
            }]
        );
        assert_eq!(
            devices.not_covered,
            [BlindSpot {
                what: "A sound input of an app".into(),
                detail: "What it is could not be read for 40s, so whether a program provides it is not known.".into()
            }]
        );
    }

    #[test]
    fn one_second_with_no_sound_input_listed_is_not_stated_and_takes_nothing_from_the_inputs_that_were() {
        let on_the_built_in_devices = second(vec![idle(built_in_camera())], vec![built_in_microphone("Meeting")]);
        let mut seen = after(30, &on_the_built_in_devices);
        watch(&mut seen, 1, &listening_with_no_sound_input_listed(&["Meeting"]));
        watch(&mut seen, 30, &on_the_built_in_devices);
        let devices = over(&seen, 61);
        assert_eq!(
            seen_and_measured(&devices.camera_and_microphone.sound_inputs[0].lines),
            [("Had the built-in microphone as a sound input", Some("1m 00s"))]
        );
        assert_eq!(devices.not_covered, []);
    }

    #[test]
    fn an_app_that_listens_while_sound_inputs_cannot_be_read_has_no_line_of_an_unread_kind() {
        let mut seen = DevicesSeen::default();
        let unreadable = Environment { can_read_sound_inputs: false, ..Environment::with_nothing_out_of_view() };
        for _ in 0..60 {
            seen.record(&listening_with_no_sound_input_listed(&["Meeting", ""]), &unreadable);
        }
        assert!(
            over(&seen, 60).camera_and_microphone.sound_inputs.is_empty(),
            "coverage says it for every app at once"
        );
        let readable = after(60, &listening_with_no_sound_input_listed(&[""]));
        assert_eq!(over(&readable, 60).camera_and_microphone.sound_inputs, [], "an app with no name is no app");
    }

    #[test]
    fn an_app_that_listens_under_a_name_made_to_change_a_face_or_a_voice_has_the_match_stated_apart_from_sound_inputs()
    {
        let unreadable = Environment { can_read_sound_inputs: false, ..Environment::with_nothing_out_of_view() };
        let listening = listening_with_no_sound_input_listed(&["Voicemod", "OBS"]);
        let mut seen = DevicesSeen::default();
        for _ in 0..600 {
            seen.record(&listening, &unreadable);
        }
        let stated = over(&seen, 600).camera_and_microphone;
        assert_eq!(
            stated.programs_by_name,
            [LinesOfAnApp {
                app: "Voicemod".into(),
                lines: vec![DeviceLine {
                    seen: "Used the microphone, and carries the name of a program made to change a face or a voice"
                        .into(),
                    measure: Some("10m 00s".into()),
                    note: Some(
                        "Matched by name. This does not show that it was applied to the call, or to anything.".into()
                    )
                }]
            }]
        );
        assert_eq!(stated.sound_inputs, [], "a match by name is not a sound input, and is read where inputs are not");

        let where_inputs_are_read = over(&after(600, &listening), 600).camera_and_microphone;
        assert_eq!(where_inputs_are_read.programs_by_name, stated.programs_by_name);
        assert_eq!(
            where_inputs_are_read.sound_inputs.iter().map(|of_an_app| of_an_app.app.as_str()).collect::<Vec<_>>(),
            ["OBS", "Voicemod"]
        );
        assert_eq!(over(&after(9, &listening), 9).camera_and_microphone.programs_by_name, []);
    }

    #[test]
    fn no_line_says_a_word_that_reads_as_an_accusation() {
        let everything = second(
            vec![camera_of_a_program(), built_in_camera(), camera(DeclaredDeviceKind::External, apples("usb"))],
            vec![
                software_microphone("Meeting"),
                built_in_microphone("Meeting"),
                also_an_output(software_microphone("Meeting")),
                software_microphone("Voicemod"),
            ],
        );
        let devices = over(&after(60, &everything), 60);
        let part = &devices.camera_and_microphone;
        assert!(!part.programs_by_name.is_empty() && part.sound_inputs[0].lines.len() == 3, "{part:?}");
        let lines = part
            .cameras
            .iter()
            .chain(part.sound_inputs.iter().flat_map(|sound_inputs| &sound_inputs.lines))
            .chain(part.programs_by_name.iter().flat_map(|program| &program.lines));
        for line in lines {
            let said = format!("{} {}", line.seen, line.note.clone().unwrap_or_default()).to_lowercase();
            for word in ["deepfake", "fake", "detected", "virtual", "not hardware", "suspicious", "its microphone"] {
                assert!(!said.contains(word), "\"{word}\" in: {said}");
            }
        }
    }
}
