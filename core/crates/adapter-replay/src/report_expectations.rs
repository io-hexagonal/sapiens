// SPDX-License-Identifier: AGPL-3.0-only
use std::fmt::Debug;

use sapiens_domain::{
    CameraAndMicrophone, CameraAndMicrophoneLevel, DeviceLine, EndedBy, FocusStretch, LinesOfAnApp, SessionReport,
    SoftwareDevices,
};
use serde::{Deserialize, Deserializer, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ReportExpectations {
    #[serde(default)]
    pub has_invitation: Option<bool>,
    #[serde(default)]
    pub is_rehearsal: Option<bool>,
    #[serde(default)]
    pub ended_by: Option<EndedBy>,
    #[serde(default)]
    pub seconds_covered: Option<u64>,
    #[serde(default)]
    pub not_covered: Option<Vec<String>>,
    #[serde(default)]
    pub apps: Vec<ReportedAppExpectation>,
    #[serde(default)]
    pub parts_of_the_operating_system_left_out: Option<u32>,
    #[serde(default)]
    pub timeline: Option<Vec<FocusStretch>>,
    #[serde(default)]
    pub camera_and_microphone: Option<ExpectedCameraAndMicrophone>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExpectedCameraAndMicrophone {
    pub cameras: Vec<ExpectedDeviceLine>,
    pub sound_inputs: Vec<ExpectedLinesOfAnApp>,
    pub programs_by_name: Vec<ExpectedLinesOfAnApp>,
    #[serde(deserialize_with = "stated_even_when_none")]
    pub finding: Option<ExpectedCameraAndMicrophoneFinding>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExpectedCameraAndMicrophoneFinding {
    pub level: CameraAndMicrophoneLevel,
    pub software_devices: SoftwareDevices,
}

fn stated_even_when_none<'de, Reader, Value>(reader: Reader) -> Result<Option<Value>, Reader::Error>
where
    Reader: Deserializer<'de>,
    Value: Deserialize<'de>,
{
    Option::<Value>::deserialize(reader)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExpectedLinesOfAnApp {
    pub app: String,
    pub lines: Vec<ExpectedDeviceLine>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExpectedDeviceLine {
    pub seen: String,
    #[serde(default)]
    pub measure: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

impl ExpectedDeviceLine {
    fn is_met_by(&self, line: &DeviceLine) -> bool {
        let is_the_measure_as_stated =
            self.measure.as_ref().is_none_or(|measure| line.measure.as_ref() == Some(measure));
        let is_the_note_as_stated =
            self.note.as_ref().is_none_or(|note| line.note.as_ref().is_some_and(|found| found.contains(note.as_str())));
        line.seen.contains(&self.seen) && is_the_measure_as_stated && is_the_note_as_stated
    }
}

fn are_met_in_order(expected: &[ExpectedDeviceLine], lines: &[DeviceLine]) -> bool {
    expected.len() == lines.len() && expected.iter().zip(lines).all(|(expected, line)| expected.is_met_by(line))
}

impl ExpectedCameraAndMicrophone {
    fn unmet_by(&self, found: Option<&CameraAndMicrophone>) -> Vec<String> {
        let Some(found) = found else {
            return vec!["report: expected a camera and microphone part, found none".to_string()];
        };
        let mut failures: Vec<String> = Vec::new();
        if !are_met_in_order(&self.cameras, &found.cameras) {
            failures.push(format!("report: expected camera lines {:?}, found {:?}", self.cameras, found.cameras));
        }
        failures.extend(unmet_lines_by_app("sound inputs", &self.sound_inputs, &found.sound_inputs));
        failures.extend(unmet_lines_by_app("programs by name", &self.programs_by_name, &found.programs_by_name));
        let found_finding = found.finding.as_ref().map(|finding| ExpectedCameraAndMicrophoneFinding {
            level: finding.level,
            software_devices: finding.software_devices,
        });
        if found_finding != self.finding {
            failures.push(format!(
                "report: expected the camera and microphone finding {:?}, found {found_finding:?}",
                self.finding
            ));
        }
        failures
    }
}

fn unmet_lines_by_app(of: &str, expected: &[ExpectedLinesOfAnApp], found: &[LinesOfAnApp]) -> Vec<String> {
    let expected_apps = expected.iter().map(|expected| expected.app.as_str()).collect::<Vec<_>>().join(", ");
    let found_apps = found.iter().map(|found| found.app.as_str()).collect::<Vec<_>>().join(", ");
    if expected_apps != found_apps {
        return vec![format!("report: expected {of} of [{expected_apps}], found those of [{found_apps}]")];
    }
    expected
        .iter()
        .zip(found)
        .filter(|(expected, found)| !are_met_in_order(&expected.lines, &found.lines))
        .map(|(expected, found)| {
            format!("report: {}: expected {of} {:?}, found {:?}", expected.app, expected.lines, found.lines)
        })
        .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ReportedAppExpectation {
    pub app: String,
    #[serde(default)]
    pub is_absent: bool,
    #[serde(default)]
    pub has_finding: Option<bool>,
    #[serde(default)]
    pub is_within_policy: Option<bool>,
    #[serde(default)]
    pub microphone_seconds: Option<u32>,
    #[serde(default)]
    pub has_icon: Option<bool>,
}

impl ReportExpectations {
    pub fn unmet_by(&self, report: &SessionReport) -> Vec<String> {
        let not_covered: Vec<String> = report.not_covered.iter().map(|spot| spot.what.clone()).collect();
        let about_the_session = [
            difference("an invitation:", self.has_invitation.as_ref(), &report.invitation.is_some()),
            difference("a rehearsal:", self.is_rehearsal.as_ref(), &report.session.is_rehearsal),
            difference("ended by", self.ended_by.as_ref(), &report.session.ended_by),
            difference("seconds covered:", self.seconds_covered.as_ref(), &report.session.seconds_covered),
            difference("not covered:", self.not_covered.as_ref(), &not_covered),
            difference(
                "parts of the operating system left out:",
                self.parts_of_the_operating_system_left_out.as_ref(),
                &report.parts_of_the_operating_system_left_out,
            ),
            difference("the timeline", self.timeline.as_ref(), &report.timeline),
        ];
        let about_the_apps = self.apps.iter().flat_map(|expected| expected.unmet_by(report));
        let about_the_devices = self
            .camera_and_microphone
            .iter()
            .flat_map(|expected| expected.unmet_by(report.camera_and_microphone.as_ref()));
        about_the_session.into_iter().flatten().chain(about_the_apps).chain(about_the_devices).collect()
    }
}

fn difference<T: PartialEq + Debug>(what: &str, expected: Option<&T>, found: &T) -> Option<String> {
    let expected = expected.filter(|expected| *expected != found)?;
    Some(format!("report: expected {what} {expected:?}, found {found:?}"))
}

impl ReportedAppExpectation {
    fn unmet_by(&self, report: &SessionReport) -> Vec<String> {
        let app = &self.app;
        let found = report.apps.iter().find(|found| found.name == *app);
        if self.is_absent {
            return found.map(|_| format!("report: {app} should be absent")).into_iter().collect();
        }
        let Some(found) = found else {
            return vec![format!("report: {app} is missing")];
        };
        let mut failures: Vec<String> = Vec::new();
        if let Some(expected) = self.has_finding {
            if found.finding.is_some() != expected {
                failures.push(format!("report: {app}: expected a finding: {expected}, found {:?}", found.finding));
            }
        }
        let is_within_policy = found.finding.as_ref().map(|finding| finding.is_within_policy);
        match (self.is_within_policy, is_within_policy) {
            (Some(expected), Some(found)) if expected != found => {
                failures.push(format!("report: {app}: expected within policy {expected}, found {found}"));
            }
            (Some(_), None) => failures.push(format!("report: {app}: expected a finding, found none")),
            _ => {}
        }
        if let Some(expected) = self.microphone_seconds {
            if found.microphone_seconds != expected {
                failures.push(format!(
                    "report: {app}: expected {expected} microphone seconds, found {}",
                    found.microphone_seconds
                ));
            }
        }
        if let Some(expected) = self.has_icon {
            if found.icon.is_some() != expected {
                failures.push(format!("report: {app}: expected an icon {expected}, found {:?}", found.icon));
            }
        }
        failures
    }
}
