// SPDX-License-Identifier: AGPL-3.0-only
pub(crate) mod processes {
    use std::collections::BTreeMap;

    use sapiens_domain::Origin;

    #[derive(Debug)]
    pub(crate) struct Processes;

    impl Processes {
        pub fn new() -> Self {
            Processes
        }

        #[expect(clippy::unused_self, reason = "the same method reads the machine on Windows, where it uses self")]
        pub fn reset(&mut self) {}

        #[expect(clippy::unused_self, reason = "the same method reads the machine on Windows, where it uses self")]
        pub fn cpu_by_app(&mut self) -> BTreeMap<String, f64> {
            BTreeMap::new()
        }

        #[expect(clippy::unused_self, reason = "the same method reads the machine on Windows, where it uses self")]
        pub fn origin_of(&mut self, _app: &str) -> Origin {
            Origin::default()
        }
    }

    pub(crate) fn app_of(_pid: u32) -> Option<String> {
        None
    }
}

pub(crate) mod windows {
    use sapiens_ports::driven::ObservedWindow;

    pub(crate) fn on_screen() -> Vec<ObservedWindow> {
        Vec::new()
    }

    pub(crate) fn off_screen_hidden_from_capture() -> Vec<ObservedWindow> {
        Vec::new()
    }
}

pub(crate) mod audio {
    use sapiens_ports::driven::AudioActivity;

    pub(crate) fn activity() -> AudioActivity {
        AudioActivity::default()
    }
}

pub(crate) mod focus {
    use sapiens_ports::driven::Focus;

    pub(crate) fn focus() -> Focus {
        Focus::default()
    }
}

pub(crate) mod input {
    use sapiens_ports::driven::InputTotals;

    pub(crate) fn start_counting() {}

    pub(crate) fn totals() -> InputTotals {
        InputTotals::default()
    }
}

pub(crate) mod environment {
    use sapiens_domain::Environment;

    pub(crate) fn facts() -> Environment {
        Environment {
            can_read_keyboard_focus: false,
            can_read_whether_windows_hide_from_capture: false,
            can_read_microphone_devices: false,
            can_read_cameras: false,
            ..Environment::with_nothing_out_of_view()
        }
    }
}
