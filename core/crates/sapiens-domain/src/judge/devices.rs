// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::{BTreeMap, BTreeSet};

use crate::blind_spot::BlindSpot;
use crate::camera_and_microphone::{
    CameraAndMicrophone, CameraAndMicrophoneFinding, CameraAndMicrophoneLevel, DeviceLine, LinesOfAnApp,
    SoftwareDevices,
};
use crate::device_facts::{Camera, DeclaredDeviceKind, DeviceProvider, SoundInput};
use crate::duration_in_words::duration_in_words;
use crate::environment::Environment;
use crate::listed::face_and_voice_programs::is_named_as_a_program_made_to_change_a_face_or_a_voice;
use crate::session_evidence::DevicesOverTheSession;
use crate::snapshot::SecondSnapshot;

use super::coverage::CAMERAS;

const SHORTEST_STATED_DEVICE_SECONDS: u32 = 10;

const WHAT_THE_CAMERA_REPORTS: &str = "This is what the camera reports about itself.";
const WHAT_THE_MICROPHONE_REPORTS: &str = "This is what the microphone reports about itself.";
macro_rules! what_else_is_a_software_camera {
    () => {
        "Presenter tools, background tools and a phone used as a webcam are software cameras too."
    };
}
macro_rules! what_else_is_a_software_microphone {
    () => {
        "Noise removal, mixers and recording tools are software microphones too."
    };
}

const WHAT_ELSE_IS_A_SOFTWARE_CAMERA: &str = what_else_is_a_software_camera!();
const WHAT_A_SOFTWARE_CAMERA_IS: &str = concat!(
    "A software camera is a program that acts as a camera and can show any picture. ",
    what_else_is_a_software_camera!(),
    " Which app used it is not known, and this does not show that the face was changed."
);
const WHAT_A_SOFTWARE_MICROPHONE_IS: &str = concat!(
    "A software microphone is a program that acts as a microphone and can carry any sound. ",
    what_else_is_a_software_microphone!(),
    " This does not show that the voice was changed."
);
const WHAT_BOTH_CAMERAS_AT_ONCE_FITS: &str = "A program that takes the real camera's picture and passes it on looks \
    like this. So does an app using the built-in camera while a software camera runs. Which of the two it was is not \
    known.";
const WHETHER_IT_IS_A_SOFTWARE_MICROPHONE_IS_NOT_KNOWN: &str = "Whether it is a software microphone is not known.";
const WHAT_A_CAMERA_THAT_IS_OFF_LOOKS_LIKE: &str = "A call with the camera switched off looks the same.";
const WHAT_AN_APP_THAT_CANCELS_ECHO_LISTS: &str = "Call apps list their speaker beside their microphone to cancel \
    echo, so this does not show that it took sound in from this device.";
const WHAT_A_MATCHED_NAME_DOES_NOT_SHOW: &str =
    "Matched by name only. This does not show that it was used on the call, or on anything.";

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum DeviceKind {
    Software { maker_or_identifier: Option<String> },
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

    fn is_software(&self) -> bool {
        matches!(self, DeviceKind::Software { .. })
    }
}

fn kind_of_camera(camera: &Camera) -> DeviceKind {
    let Some(provider) = &camera.provider else { return DeviceKind::NotKnown(NotRead::WhoProvidesIt) };
    if !provider.is_part_of_the_operating_system {
        return DeviceKind::Software { maker_or_identifier: maker_or_identifier_of(Some(provider)) };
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
            DeviceKind::Software { maker_or_identifier: maker_or_identifier_of(device.provider.as_ref()) }
        }
        DeclaredDeviceKind::BuiltIn if is_provided_by_the_operating_system => DeviceKind::BuiltIn,
        DeclaredDeviceKind::External => DeviceKind::External,
        DeclaredDeviceKind::Phone => DeviceKind::Phone,
        DeclaredDeviceKind::BuiltIn | DeclaredDeviceKind::Combined | DeclaredDeviceKind::Unknown => {
            DeviceKind::NotKnown(NotRead::WhatKindItDeclares)
        }
    }
}

fn maker_or_identifier_of(provider: Option<&DeviceProvider>) -> Option<String> {
    let maker = provider.and_then(|provider| provider.maker.as_deref()).filter(|maker| !maker.trim().is_empty());
    let identifier = provider.map(|provider| provider.identifier.as_str());
    maker.or(identifier).map(str::to_string)
}

fn made_by(maker_or_identifier: Option<&str>) -> String {
    match maker_or_identifier {
        Some(maker_or_identifier) => format!(", made by {maker_or_identifier}"),
        None => "; its maker could not be read".to_string(),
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
    seconds_the_use_of_a_software_camera_was_not_known: u32,
    seconds_the_use_of_another_camera_was_not_known: u32,
    seconds_any_camera_was_in_use: u32,
    seconds_the_built_in_camera_was_in_use_beside_a_software_one: u32,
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
        if of_unknown_use.iter().any(DeviceKind::is_software) {
            add_one(&mut self.seconds_the_use_of_a_software_camera_was_not_known);
        }
        if of_unknown_use.iter().any(|kind| !kind.is_software()) {
            add_one(&mut self.seconds_the_use_of_another_camera_was_not_known);
        }
        let in_use: BTreeSet<DeviceKind> =
            cameras.iter().filter(|camera| camera.is_in_use == Some(true)).map(kind_of_camera).collect();
        if !in_use.is_empty() {
            add_one(&mut self.seconds_any_camera_was_in_use);
        }
        if in_use.iter().any(DeviceKind::is_software) && in_use.contains(&DeviceKind::BuiltIn) {
            add_one(&mut self.seconds_the_built_in_camera_was_in_use_beside_a_software_one);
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
        let were_cameras_readable_in_every_second_observed =
            seconds_observed > 0 && self.seconds_cameras_were_readable == seconds_observed;
        let were_cameras_readable_in_every_second =
            is_every_second_of_the_session_known && were_cameras_readable_in_every_second_observed;
        let camera_and_microphone = CameraAndMicrophone {
            cameras: self.camera_lines(were_cameras_readable_in_every_second),
            sound_inputs: self.sound_inputs(),
            programs_by_name: self.programs_by_name(),
            finding: self.finding(),
        };
        DevicesOverTheSession {
            camera_and_microphone,
            not_covered: self.not_covered(were_cameras_readable_in_every_second_observed),
        }
    }

    fn camera_lines(&self, were_cameras_readable_in_every_second: bool) -> Vec<DeviceLine> {
        let was_a_camera_seen_and_the_use_of_each_known = self.seconds_a_camera_was_listed > 0
            && self.seconds_the_use_of_a_software_camera_was_not_known == 0
            && self.seconds_the_use_of_another_camera_was_not_known == 0;
        if self.seconds_any_camera_was_in_use == 0
            && were_cameras_readable_in_every_second
            && was_a_camera_seen_and_the_use_of_each_known
        {
            return vec![DeviceLine::stating("No camera was on at any time in the session")
                .noting(WHAT_A_CAMERA_THAT_IS_OFF_LOOKS_LIKE)];
        }
        let mut lines: Vec<DeviceLine> = stated(&self.seconds_by_camera_in_use)
            .filter_map(|(kind, seconds)| Some(camera_line(kind)?.lasting(seconds)))
            .collect();
        if let Some(seconds_beside) = self.seconds_the_built_in_camera_was_stated_beside_a_software_one() {
            lines.push(
                DeviceLine::stating("The built-in camera and a software camera were on at the same time")
                    .lasting(seconds_beside)
                    .noting(WHAT_BOTH_CAMERAS_AT_ONCE_FITS),
            );
        }
        lines
    }

    fn seconds_the_built_in_camera_was_stated_beside_a_software_one(&self) -> Option<u32> {
        Some(self.seconds_the_built_in_camera_was_in_use_beside_a_software_one).filter(|seconds| is_stated(*seconds))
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
                    "Used the microphone, and has the name of a known face or voice changer",
                )
                .lasting(seconds)
                .noting(WHAT_A_MATCHED_NAME_DOES_NOT_SHOW)],
            })
            .collect()
    }

    fn finding(&self) -> Option<CameraAndMicrophoneFinding> {
        let is_a_software_camera_stated = stated(&self.seconds_by_camera_in_use).any(|(kind, _)| kind.is_software());
        let is_a_software_microphone_stated = self.sound_inputs_by_app.values().any(|seen| {
            stated(&seen.seconds_by_input)
                .any(|(input, _)| matches!(input, ListedAmongSoundInputs::AsASoundInput(kind) if kind.is_software()))
        });
        let software_devices = match (is_a_software_camera_stated, is_a_software_microphone_stated) {
            (true, true) => SoftwareDevices::CameraAndMicrophone,
            (true, false) => SoftwareDevices::Camera,
            (false, true) => SoftwareDevices::Microphone,
            (false, false) => return None,
        };
        let is_the_built_in_camera_stated_beside_a_software_one =
            self.seconds_the_built_in_camera_was_stated_beside_a_software_one().is_some();
        let is_worth_a_closer_look = software_devices == SoftwareDevices::CameraAndMicrophone
            || is_the_built_in_camera_stated_beside_a_software_one;
        let is_a_program_stated_by_name =
            stated(&self.seconds_listening_by_app_named_as_made_to_change_a_face_or_a_voice).next().is_some();
        let level = match (is_worth_a_closer_look, is_a_program_stated_by_name) {
            (false, _) => CameraAndMicrophoneLevel::SoftwareDeviceUse,
            (true, false) => CameraAndMicrophoneLevel::Suspected,
            (true, true) => CameraAndMicrophoneLevel::AlteredCameraOrVoice,
        };
        Some(CameraAndMicrophoneFinding::new(level, software_devices))
    }

    fn not_covered(&self, were_cameras_readable_in_every_second_observed: bool) -> Vec<BlindSpot> {
        let mut not_covered: Vec<BlindSpot> = Vec::new();
        if were_cameras_readable_in_every_second_observed && self.seconds_a_camera_was_listed == 0 {
            not_covered.push(BlindSpot {
                what: CAMERAS.to_string(),
                detail: "No camera was found on this computer, so whether one was on is not known.".to_string(),
            });
        }
        let seconds_not_known = self.seconds_the_use_of_a_software_camera_was_not_known;
        if seconds_not_known > 0 {
            not_covered.push(BlindSpot {
                what: "Whether a software camera was on".to_string(),
                detail: format!(
                    "Could not be read for {}. {WHAT_ELSE_IS_A_SOFTWARE_CAMERA}",
                    duration_in_words(seconds_not_known)
                ),
            });
        }
        if self.seconds_the_use_of_another_camera_was_not_known > 0 {
            not_covered.push(BlindSpot {
                what: "Whether a camera was on".to_string(),
                detail: format!(
                    "Could not be read for {}.",
                    duration_in_words(self.seconds_the_use_of_another_camera_was_not_known)
                ),
            });
        }
        for (kind, seconds) in stated(&self.seconds_by_camera_in_use) {
            let DeviceKind::NotKnown(not_read) = kind else { continue };
            let how_long = duration_in_words(seconds);
            let detail = match not_read {
                NotRead::WhoProvidesIt => format!(
                    "Who makes it could not be read for {how_long}, so whether it is a software camera is not known."
                ),
                NotRead::WhatKindItDeclares => {
                    format!("What kind of camera it is could not be read for {how_long}. It is part of the operating system.")
                }
            };
            not_covered.push(BlindSpot { what: "A camera that was on".to_string(), detail });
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
                what: "A microphone of an app".to_string(),
                detail: format!(
                    "What it is could not be read for {}, so whether it is a software microphone is not known.",
                    duration_in_words(seconds)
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
                what: "Whether a camera or microphone that reports itself as hardware really is".to_string(),
                detail: "Sapiens reads what a device reports about itself and who makes it.".to_string(),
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
        DeviceKind::Software { maker_or_identifier } => Some(
            DeviceLine::stating(format!("A software camera was on{}", made_by(maker_or_identifier.as_deref())))
                .noting(WHAT_A_SOFTWARE_CAMERA_IS),
        ),
        DeviceKind::BuiltIn => Some(DeviceLine::stating("The built-in camera was on")),
        DeviceKind::External => Some(DeviceLine::stating("An external camera was on").noting(WHAT_THE_CAMERA_REPORTS)),
        DeviceKind::Phone => Some(DeviceLine::stating("A phone camera was on").noting(WHAT_THE_CAMERA_REPORTS)),
        DeviceKind::NotKnown(_) => None,
    }
}

fn sound_input_line(input: &DeviceKind, is_beside_another: bool) -> DeviceLine {
    match input {
        DeviceKind::Software { maker_or_identifier } if is_beside_another => DeviceLine::stating(format!(
            "Had two microphones at once, one of them software{}",
            made_by(maker_or_identifier.as_deref())
        ))
        .noting(WHAT_A_SOFTWARE_MICROPHONE_IS),
        DeviceKind::Software { maker_or_identifier } => DeviceLine::stating(format!(
            "Took its sound from a software microphone{}",
            made_by(maker_or_identifier.as_deref())
        ))
        .noting(WHAT_A_SOFTWARE_MICROPHONE_IS),
        DeviceKind::BuiltIn => DeviceLine::stating("Used the built-in microphone"),
        DeviceKind::External => DeviceLine::stating("Used an external microphone").noting(WHAT_THE_MICROPHONE_REPORTS),
        DeviceKind::Phone => DeviceLine::stating("Used a phone as a microphone").noting(WHAT_THE_MICROPHONE_REPORTS),
        DeviceKind::NotKnown(_) => DeviceLine::stating("Used a microphone that could not be identified")
            .noting(WHETHER_IT_IS_A_SOFTWARE_MICROPHONE_IS_NOT_KNOWN),
    }
}

fn line_of_what_may_only_be_a_sound_output(kind: &DeviceKind) -> DeviceLine {
    let (what, made_by) = match kind {
        DeviceKind::Software { maker_or_identifier } => {
            ("a software sound device", made_by(maker_or_identifier.as_deref()))
        }
        DeviceKind::BuiltIn => ("a built-in sound device", String::new()),
        DeviceKind::External => ("an external sound device", String::new()),
        DeviceKind::Phone => ("a phone", String::new()),
        DeviceKind::NotKnown(_) => ("a sound device that could not be identified", String::new()),
    };
    DeviceLine::stating(format!("Had {what} listed as both a microphone and a speaker{made_by}"))
        .noting(WHAT_AN_APP_THAT_CANCELS_ECHO_LISTS)
}

fn stated<Device>(seconds_by_device: &BTreeMap<Device, u32>) -> impl Iterator<Item = (&Device, u32)> {
    seconds_by_device.iter().map(|(device, seconds)| (device, *seconds)).filter(|(_, seconds)| is_stated(*seconds))
}

fn is_stated(seconds: u32) -> bool {
    seconds >= SHORTEST_STATED_DEVICE_SECONDS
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

    fn software_camera() -> Camera {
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
            [DeviceLine { seen: "The built-in camera was on".into(), measure: Some("30m 02s".into()), note: None }]
        );
        assert_eq!(devices.not_covered, []);
    }

    #[test]
    fn a_software_camera_is_stated_with_its_provider_and_with_what_reads_the_same() {
        let devices = over(&after(1862, &second(vec![software_camera()], vec![])), 1862);
        let line = &devices.camera_and_microphone.cameras[0];
        assert_eq!(line.seen, "A software camera was on, made by OBS Project");
        assert_eq!(line.measure.as_deref(), Some("31m 02s"));
        assert_eq!(line.note.as_deref(), Some(WHAT_A_SOFTWARE_CAMERA_IS));
        assert_eq!(devices.camera_and_microphone.cameras.len(), 1);
    }

    #[test]
    fn a_camera_is_software_when_its_provider_is_not_the_operating_system_whatever_it_declares() {
        let declares_built_in =
            camera(DeclaredDeviceKind::BuiltIn, third_party("com.example.camera", Some("Example Ltd")));
        let devices = over(&after(10, &second(vec![declares_built_in], vec![])), 10);
        assert!(
            devices.camera_and_microphone.cameras[0].seen == "A software camera was on, made by Example Ltd",
            "{:?}",
            devices.camera_and_microphone.cameras
        );
    }

    #[test]
    fn a_software_device_is_stated_by_the_maker_of_its_provider_or_else_by_the_identifier() {
        let made_by_its_provider =
            |provider: Option<&DeviceProvider>| made_by(maker_or_identifier_of(provider).as_deref());
        let provider = third_party("com.example.camera", Some("Example Ltd"));
        assert_eq!(made_by_its_provider(Some(&provider)), ", made by Example Ltd");
        let without_a_maker = third_party("com.example.camera", None);
        assert_eq!(made_by_its_provider(Some(&without_a_maker)), ", made by com.example.camera");
        let with_a_blank_maker = third_party("com.example.camera", Some(" "));
        assert_eq!(made_by_its_provider(Some(&with_a_blank_maker)), ", made by com.example.camera");
        assert_eq!(made_by_its_provider(None), "; its maker could not be read");
    }

    #[test]
    fn the_built_in_camera_in_use_beside_a_software_one_is_stated_as_fitting_both_readings() {
        let both = second(vec![software_camera(), built_in_camera()], vec![]);
        let mut seen = after(1858, &both);
        watch(&mut seen, 4, &second(vec![software_camera()], vec![]));
        let devices = over(&seen, 1862);
        let lines = seen_and_measured(&devices.camera_and_microphone.cameras);
        assert_eq!(lines.len(), 3, "{lines:?}");
        assert_eq!(lines[0].1, Some("31m 02s"));
        assert_eq!(lines[1], ("The built-in camera was on", Some("30m 58s")));
        assert_eq!(lines[2].0, "The built-in camera and a software camera were on at the same time");
        assert_eq!(devices.camera_and_microphone.cameras[2].note.as_deref(), Some(WHAT_BOTH_CAMERAS_AT_ONCE_FITS));
        assert_eq!(lines[2].1, Some("30m 58s"));
    }

    #[test]
    fn a_camera_is_stated_from_ten_seconds_in_use_and_not_one_below() {
        let nine = over(&after(SHORTEST_STATED_DEVICE_SECONDS - 1, &second(vec![software_camera()], vec![])), 9);
        assert_eq!(nine.camera_and_microphone.cameras, [], "neither a camera line nor that no camera was in use");
        let ten = over(&after(SHORTEST_STATED_DEVICE_SECONDS, &second(vec![software_camera()], vec![])), 10);
        assert_eq!(ten.camera_and_microphone.cameras.len(), 1);
    }

    #[test]
    fn a_camera_that_is_listed_and_not_in_use_is_not_a_camera_in_use() {
        let devices = over(&after(60, &second(vec![idle(software_camera())], vec![])), 60);
        assert_eq!(seen_and_measured(&devices.camera_and_microphone.cameras), [(THAT_NO_CAMERA_WAS_IN_USE, None)]);
    }

    fn idle(camera: Camera) -> Camera {
        Camera { is_in_use: Some(false), ..camera }
    }

    fn of_unknown_use(camera: Camera) -> Camera {
        Camera { is_in_use: None, ..camera }
    }

    const THAT_NO_CAMERA_WAS_IN_USE: &str = "No camera was on at any time in the session";

    #[test]
    fn that_no_camera_was_in_use_is_said_only_when_every_second_of_the_session_was_readable() {
        let idle_camera = second(vec![idle(built_in_camera())], vec![]);
        let devices = over(&after(60, &idle_camera), 60);
        assert_eq!(
            devices.camera_and_microphone.cameras,
            [DeviceLine {
                seen: THAT_NO_CAMERA_WAS_IN_USE.into(),
                measure: None,
                note: Some("A call with the camera switched off looks the same.".into())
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
                what: CAMERAS.into(),
                detail: "No camera was found on this computer, so whether one was on is not known.".into()
            }]
        );

        let mut listed_for_one_second = after(59, &second(vec![], vec![]));
        watch(&mut listed_for_one_second, 1, &second(vec![idle(built_in_camera())], vec![]));
        let devices = over(&listed_for_one_second, 60);
        assert_eq!(seen_and_measured(&devices.camera_and_microphone.cameras), [(THAT_NO_CAMERA_WAS_IN_USE, None)]);
        assert_eq!(devices.not_covered, []);

        assert_eq!(over(&DevicesSeen::default(), 0).not_covered, [], "nothing was read, which coverage says itself");

        let mut unreadable_for_a_second = after(59, &second(vec![], vec![]));
        let without_cameras = Environment { can_read_cameras: false, ..Environment::with_nothing_out_of_view() };
        unreadable_for_a_second.record(&second(vec![], vec![]), &without_cameras);
        assert_eq!(over(&unreadable_for_a_second, 60).not_covered, [], "coverage says it for the cameras, once");
    }

    #[test]
    fn a_software_camera_whose_use_is_not_known_is_never_in_use_and_keeps_the_built_in_one_stated() {
        let both = second(vec![of_unknown_use(software_camera()), built_in_camera()], vec![]);
        let devices = over(&after(75, &both), 75);
        assert_eq!(
            seen_and_measured(&devices.camera_and_microphone.cameras),
            [("The built-in camera was on", Some("1m 15s"))]
        );
        assert_eq!(
            devices.not_covered,
            [BlindSpot {
                what: "Whether a software camera was on".into(),
                detail: "Could not be read for 1m 15s. Presenter tools, background tools and a phone used as a webcam \
                         are software cameras too."
                    .into()
            }]
        );
    }

    #[test]
    fn that_no_camera_was_in_use_is_not_said_when_the_use_of_one_was_not_known_for_a_single_second() {
        let idle_camera = second(vec![idle(built_in_camera())], vec![]);
        let mut seen = after(59, &idle_camera);
        watch(&mut seen, 1, &second(vec![idle(built_in_camera()), of_unknown_use(software_camera())], vec![]));
        let devices = over(&seen, 60);
        assert_eq!(devices.camera_and_microphone.cameras, []);
        assert_eq!(
            devices.not_covered.iter().map(|spot| (spot.what.as_str(), spot.detail.as_str())).collect::<Vec<_>>(),
            [(
                "Whether a software camera was on",
                "Could not be read for 1s. Presenter tools, background tools and a phone used as a webcam are software \
                 cameras too."
            )]
        );

        let unknown_of_another_kind = second(vec![of_unknown_use(built_in_camera())], vec![]);
        let devices = over(&after(40, &unknown_of_another_kind), 40);
        assert_eq!(devices.camera_and_microphone.cameras, []);
        assert_eq!(
            devices.not_covered,
            [BlindSpot { what: "Whether a camera was on".into(), detail: "Could not be read for 40s.".into() }]
        );
    }

    #[test]
    fn cameras_a_host_reports_while_it_says_it_cannot_read_them_are_not_counted() {
        let mut seen = DevicesSeen::default();
        let without_cameras = Environment { can_read_cameras: false, ..Environment::with_nothing_out_of_view() };
        for _ in 0..60 {
            seen.record(&second(vec![software_camera()], vec![]), &without_cameras);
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
                what: "A camera that was on".into(),
                detail: "Who makes it could not be read for 1m 15s, so whether it is a software camera is not known."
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
                    what: "A camera that was on".into(),
                    detail:
                        "What kind of camera it is could not be read for 1m 15s. It is part of the operating system."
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
            [("An external camera was on", Some("20s")), ("A phone camera was on", Some("20s")),]
        );
        assert!(devices
            .camera_and_microphone
            .cameras
            .iter()
            .all(|line| line.note.as_deref() == Some(WHAT_THE_CAMERA_REPORTS)));
        assert_eq!(
            devices.not_covered,
            [BlindSpot {
                what: "Whether a camera or microphone that reports itself as hardware really is".into(),
                detail: "Sapiens reads what a device reports about itself and who makes it.".into()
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
                    seen: "Used the built-in microphone".into(),
                    measure: Some("28m 10s".into()),
                    note: None
                }]
            }]
        );
        assert_eq!(devices.not_covered, []);
    }

    #[test]
    fn an_app_whose_only_sound_input_is_software_has_that_stated_with_what_reads_the_same() {
        let devices = over(&after(1690, &second(vec![], vec![software_microphone("Meeting")])), 1690);
        assert_eq!(
            devices.camera_and_microphone.sound_inputs[0].lines,
            [DeviceLine {
                seen: "Took its sound from a software microphone, made by Existential \
                       Audio Inc."
                    .into(),
                measure: Some("28m 10s".into()),
                note: Some(WHAT_A_SOFTWARE_MICROPHONE_IS.into())
            }]
        );
    }

    #[test]
    fn a_software_sound_input_beside_another_input_is_not_said_to_be_the_input_of_the_app() {
        let both = second(vec![], vec![software_microphone("Meeting"), built_in_microphone("Meeting")]);
        let devices = over(&after(30, &both), 30);
        assert_eq!(
            seen_and_measured(&devices.camera_and_microphone.sound_inputs[0].lines),
            [
                (
                    "Had two microphones at once, one of them software, made by \
                     Existential Audio Inc.",
                    Some("30s")
                ),
                ("Used the built-in microphone", Some("30s")),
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
                [("Used a microphone that could not be identified", Some("40s"))]
            );
        }
        assert_eq!(
            devices.camera_and_microphone.sound_inputs[0].lines[0].note.as_deref(),
            Some("Whether it is a software microphone is not known.")
        );
        assert_eq!(
            devices.not_covered,
            [BlindSpot {
                what: "A microphone of an app".into(),
                detail: "What it is could not be read for 40s, so whether it is a software microphone is not known."
                    .into()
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
            [("Used an external microphone", Some("15s")), ("Used a phone as a microphone", Some("15s")),]
        );
        assert!(lines.iter().all(|line| line.note.as_deref() == Some(WHAT_THE_MICROPHONE_REPORTS)));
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
        let on_the_microphone_playing_into_a_software_device =
            second(vec![], vec![built_in_microphone("Meeting"), also_an_output(software_microphone("Meeting"))]);
        let devices = over(&after(30, &on_the_microphone_playing_into_a_software_device), 30);
        let lines = &devices.camera_and_microphone.sound_inputs[0].lines;
        assert_eq!(
            seen_and_measured(lines),
            [
                ("Used the built-in microphone", Some("30s")),
                (
                    "Had a software sound device listed as both a microphone and a speaker, made by Existential Audio \
                     Inc.",
                    Some("30s")
                ),
            ]
        );
        assert_eq!(
            lines[1].note.as_deref(),
            Some(
                "Call apps list their speaker beside their microphone to cancel echo, so this does not show that \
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
                "Took its sound from a software microphone, made by Existential Audio \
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
        assert_eq!(lines[1].seen, "Had an external sound device listed as both a microphone and a speaker");
        assert!(devices
            .not_covered
            .iter()
            .any(|spot| spot.what == "Whether a camera or microphone that reports itself as hardware really is"));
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
                    seen: "Used a microphone that could not be identified".into(),
                    measure: Some("40s".into()),
                    note: Some("Whether it is a software microphone is not known.".into())
                }]
            }]
        );
        assert_eq!(
            devices.not_covered,
            [BlindSpot {
                what: "A microphone of an app".into(),
                detail: "What it is could not be read for 40s, so whether it is a software microphone is not known."
                    .into()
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
            [("Used the built-in microphone", Some("1m 00s"))]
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
                    seen: "Used the microphone, and has the name of a known face or voice changer".into(),
                    measure: Some("10m 00s".into()),
                    note: Some(
                        "Matched by name only. This does not show that it was used on the call, or on anything.".into()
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

    fn level_after(seconds: u32, snapshot: &SecondSnapshot) -> Option<(CameraAndMicrophoneLevel, SoftwareDevices)> {
        level_of(&after(seconds, snapshot), u64::from(seconds))
    }

    fn level_of(seen: &DevicesSeen, seconds: u64) -> Option<(CameraAndMicrophoneLevel, SoftwareDevices)> {
        let finding = over(seen, seconds).camera_and_microphone.finding?;
        assert_eq!(finding.label, finding.level.label());
        Some((finding.level, finding.software_devices))
    }

    const IN_USE: CameraAndMicrophoneLevel = CameraAndMicrophoneLevel::SoftwareDeviceUse;
    const CLOSER_LOOK: CameraAndMicrophoneLevel = CameraAndMicrophoneLevel::Suspected;
    const LIKELY: CameraAndMicrophoneLevel = CameraAndMicrophoneLevel::AlteredCameraOrVoice;

    #[test]
    fn only_built_in_or_hardware_devices_or_nothing_stated_has_no_finding() {
        let built_in = second(vec![built_in_camera()], vec![built_in_microphone("Meeting")]);
        assert_eq!(level_after(300, &built_in), None);
        let hardware = second(
            vec![
                camera(DeclaredDeviceKind::External, apples("usb")),
                camera(DeclaredDeviceKind::Phone, apples("phone")),
            ],
            vec![input("Meeting", DeclaredDeviceKind::External, third_party("com.example.interface", None))],
        );
        assert_eq!(level_after(300, &hardware), None);
        assert_eq!(level_after(300, &second(vec![idle(built_in_camera())], vec![])), None);
        assert_eq!(level_of(&DevicesSeen::default(), 0), None);
    }

    #[test]
    fn one_kind_of_software_device_stated_is_a_software_device_in_use_and_says_which_kind() {
        let camera = second(vec![software_camera()], vec![built_in_microphone("Meeting")]);
        assert_eq!(level_after(300, &camera), Some((IN_USE, SoftwareDevices::Camera)));
        let microphone = second(vec![idle(built_in_camera())], vec![software_microphone("Meeting")]);
        assert_eq!(level_after(300, &microphone), Some((IN_USE, SoftwareDevices::Microphone)));
        let two_microphones_at_once =
            second(vec![], vec![software_microphone("Meeting"), built_in_microphone("Meeting")]);
        assert_eq!(level_after(300, &two_microphones_at_once), Some((IN_USE, SoftwareDevices::Microphone)));
        let finding = over(&after(300, &microphone), 300).camera_and_microphone.finding.unwrap();
        assert_eq!(finding.label, "Software device in use");
    }

    #[test]
    fn a_software_camera_and_a_software_microphone_in_one_session_are_worth_a_closer_look() {
        let both = second(vec![software_camera()], vec![software_microphone("Meeting")]);
        assert_eq!(level_after(300, &both), Some((CLOSER_LOOK, SoftwareDevices::CameraAndMicrophone)));
        let mut one_after_the_other = after(60, &second(vec![software_camera()], vec![built_in_microphone("Meeting")]));
        watch(
            &mut one_after_the_other,
            60,
            &second(vec![idle(built_in_camera())], vec![software_microphone("Meeting")]),
        );
        assert_eq!(level_of(&one_after_the_other, 120), Some((CLOSER_LOOK, SoftwareDevices::CameraAndMicrophone)));
        let finding = over(&after(300, &both), 300).camera_and_microphone.finding.unwrap();
        assert_eq!(finding.label, "Worth a closer look");
    }

    #[test]
    fn a_software_camera_on_at_the_same_time_as_the_built_in_one_is_worth_a_closer_look() {
        let beside = second(vec![software_camera(), built_in_camera()], vec![built_in_microphone("Meeting")]);
        assert_eq!(level_after(300, &beside), Some((CLOSER_LOOK, SoftwareDevices::Camera)));
    }

    #[test]
    fn either_closer_look_with_a_program_stated_by_name_is_a_likely_altered_camera_or_voice() {
        let both_and_a_changer = second(vec![software_camera()], vec![software_microphone("Voicemod")]);
        assert_eq!(level_after(300, &both_and_a_changer), Some((LIKELY, SoftwareDevices::CameraAndMicrophone)));
        let beside_and_a_changer =
            second(vec![software_camera(), built_in_camera()], vec![built_in_microphone("Voicemod")]);
        assert_eq!(level_after(300, &beside_and_a_changer), Some((LIKELY, SoftwareDevices::Camera)));
        let finding = over(&after(300, &both_and_a_changer), 300).camera_and_microphone.finding.unwrap();
        assert_eq!(finding.label, "Likely altered camera or voice");
    }

    #[test]
    fn a_program_stated_by_name_beside_one_kind_of_software_device_stays_a_software_device_in_use() {
        let microphone_and_a_changer = second(vec![idle(built_in_camera())], vec![software_microphone("Voicemod")]);
        assert_eq!(level_after(300, &microphone_and_a_changer), Some((IN_USE, SoftwareDevices::Microphone)));
    }

    #[test]
    fn a_program_stated_by_name_with_no_software_device_has_no_finding() {
        let changer_on_the_built_in_devices = second(vec![built_in_camera()], vec![built_in_microphone("Voicemod")]);
        let devices = over(&after(300, &changer_on_the_built_in_devices), 300);
        assert_eq!(devices.camera_and_microphone.programs_by_name.len(), 1);
        assert_eq!(devices.camera_and_microphone.finding, None);
        let unreadable = Environment {
            can_read_cameras: false,
            can_read_sound_inputs: false,
            ..Environment::with_nothing_out_of_view()
        };
        let mut seen = DevicesSeen::default();
        for _ in 0..300 {
            seen.record(&listening_with_no_sound_input_listed(&["Voicemod"]), &unreadable);
        }
        assert_eq!(level_of(&seen, 300), None);
    }

    #[test]
    fn a_device_that_could_not_be_read_never_raises_the_level() {
        let of_an_unread_provider = camera(DeclaredDeviceKind::External, None);
        let of_an_unread_kind = camera(DeclaredDeviceKind::Unknown, apples("com.apple.cmio.continuity"));
        let of_unknown_use_beside_the_built_in = of_unknown_use(software_camera());
        let unread_microphone = input("Meeting", DeclaredDeviceKind::Combined, None);
        let nothing_read = second(
            vec![of_an_unread_provider, of_an_unread_kind, of_unknown_use_beside_the_built_in, built_in_camera()],
            vec![unread_microphone.clone()],
        );
        assert_eq!(level_after(300, &nothing_read), None);
        assert_eq!(level_after(300, &listening_with_no_sound_input_listed(&["Meeting"])), None);

        let software_microphone_beside_an_unread_camera =
            second(vec![camera(DeclaredDeviceKind::Software, None)], vec![software_microphone("Meeting")]);
        assert_eq!(
            level_after(300, &software_microphone_beside_an_unread_camera),
            Some((IN_USE, SoftwareDevices::Microphone))
        );
        let software_camera_beside_an_unread_microphone = second(vec![software_camera()], vec![unread_microphone]);
        assert_eq!(
            level_after(300, &software_camera_beside_an_unread_microphone),
            Some((IN_USE, SoftwareDevices::Camera))
        );

        let without_devices = Environment {
            can_read_cameras: false,
            can_read_sound_inputs: false,
            ..Environment::with_nothing_out_of_view()
        };
        let mut reported_while_unreadable = DevicesSeen::default();
        for _ in 0..300 {
            reported_while_unreadable
                .record(&second(vec![software_camera()], vec![software_microphone("Meeting")]), &without_devices);
        }
        assert_eq!(level_of(&reported_while_unreadable, 300), None);
    }

    #[test]
    fn a_device_listed_only_as_both_a_microphone_and_a_speaker_never_raises_the_level() {
        let playing_into_a_software_device = second(
            vec![built_in_camera()],
            vec![built_in_microphone("Meeting"), also_an_output(software_microphone("Meeting"))],
        );
        assert_eq!(level_after(300, &playing_into_a_software_device), None);
        let with_a_software_camera = second(
            vec![software_camera()],
            vec![built_in_microphone("Meeting"), also_an_output(software_microphone("Meeting"))],
        );
        assert_eq!(level_after(300, &with_a_software_camera), Some((IN_USE, SoftwareDevices::Camera)));
    }

    #[test]
    fn a_device_or_a_program_counts_toward_the_level_from_ten_seconds_and_not_one_below() {
        let below = SHORTEST_STATED_DEVICE_SECONDS - 1;
        assert_eq!(level_after(below, &second(vec![software_camera()], vec![])), None);
        assert_eq!(level_after(below, &second(vec![], vec![software_microphone("Meeting")])), None);
        assert_eq!(
            level_after(SHORTEST_STATED_DEVICE_SECONDS, &second(vec![], vec![software_microphone("Meeting")])),
            Some((IN_USE, SoftwareDevices::Microphone))
        );

        let mut beside_for_nine_seconds = after(60, &second(vec![software_camera()], vec![]));
        watch(&mut beside_for_nine_seconds, below, &second(vec![software_camera(), built_in_camera()], vec![]));
        assert_eq!(level_of(&beside_for_nine_seconds, 69), Some((IN_USE, SoftwareDevices::Camera)));
        watch(&mut beside_for_nine_seconds, 1, &second(vec![software_camera(), built_in_camera()], vec![]));
        assert_eq!(level_of(&beside_for_nine_seconds, 70), Some((CLOSER_LOOK, SoftwareDevices::Camera)));

        let mut changer_for_nine_seconds =
            after(60, &second(vec![software_camera()], vec![software_microphone("Meeting")]));
        watch(&mut changer_for_nine_seconds, below, &listening_with_no_sound_input_listed(&["Voicemod"]));
        assert_eq!(level_of(&changer_for_nine_seconds, 69), Some((CLOSER_LOOK, SoftwareDevices::CameraAndMicrophone)));
        watch(&mut changer_for_nine_seconds, 1, &listening_with_no_sound_input_listed(&["Voicemod"]));
        assert_eq!(level_of(&changer_for_nine_seconds, 70), Some((LIKELY, SoftwareDevices::CameraAndMicrophone)));
    }

    #[test]
    fn no_line_says_a_word_that_reads_as_an_accusation() {
        let everything = second(
            vec![software_camera(), built_in_camera(), camera(DeclaredDeviceKind::External, apples("usb"))],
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
        let labels = CameraAndMicrophoneLevel::least_serious_first().map(|level| level.label().to_string());
        assert_eq!(
            part.finding.as_ref().map(|finding| finding.level),
            Some(CameraAndMicrophoneLevel::AlteredCameraOrVoice)
        );
        let fixture: serde_json::Value =
            serde_json::from_str(include_str!("../../../../fixtures/wording/words-never-said-of-devices.json"))
                .unwrap();
        let words_never_said = fixture["wordsNeverSaidOfDevices"].as_array().unwrap();
        assert!(words_never_said.len() > 5, "the words never said are missing");
        let said_in_lines = lines.map(|line| format!("{} {}", line.seen, line.note.clone().unwrap_or_default()));
        for said in said_in_lines.chain(labels) {
            let said = said.to_lowercase();
            for word in words_never_said.iter().map(|word| word.as_str().unwrap()) {
                assert!(!said.contains(word), "\"{word}\" in: {said}");
            }
        }
    }

    #[test]
    fn what_else_is_a_software_camera_or_microphone_is_the_wording_shared_with_the_site() {
        let fixture: serde_json::Value =
            serde_json::from_str(include_str!("../../../../fixtures/wording/software-devices.json")).unwrap();
        let what_else = &fixture["whatElseIsASoftwareDevice"];
        assert_eq!(what_else["camera"], what_else_is_a_software_camera!());
        assert_eq!(what_else["microphone"], what_else_is_a_software_microphone!());

        let devices = over(&after(60, &second(vec![software_camera()], vec![software_microphone("Meeting")])), 60);
        let part = &devices.camera_and_microphone;
        let camera_note = part.cameras[0].note.as_deref().unwrap();
        let microphone_note = part.sound_inputs[0].lines[0].note.as_deref().unwrap();
        assert!(camera_note.contains(what_else["camera"].as_str().unwrap()), "{camera_note}");
        assert!(microphone_note.contains(what_else["microphone"].as_str().unwrap()), "{microphone_note}");
    }
}
