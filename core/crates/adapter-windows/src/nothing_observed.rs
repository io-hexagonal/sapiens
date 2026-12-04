// SPDX-License-Identifier: AGPL-3.0-only
pub(crate) mod processes {
    use crate::program::{name_of_program, FoldersOfThisMachine};
    use crate::running_process::RunningProcess;
    use crate::signature_in_the_file::SignatureInTheFile;

    pub(crate) fn running_processes() -> Vec<RunningProcess> {
        Vec::new()
    }

    pub(crate) fn pid_of_the_shell() -> Option<u32> {
        None
    }

    pub(crate) fn folders_of_this_machine() -> FoldersOfThisMachine {
        FoldersOfThisMachine::default()
    }

    pub(crate) fn signature_in_the_file_at(_path: &str) -> SignatureInTheFile {
        SignatureInTheFile::NotTold
    }

    pub(crate) fn app_name_at(path: &str) -> String {
        name_of_program(None, path)
    }
}

pub(crate) mod windows {
    use sapiens_ports::driven::WindowsThisSecond;

    pub(crate) fn this_second() -> WindowsThisSecond {
        WindowsThisSecond::default()
    }
}

pub(crate) mod console {
    pub(crate) fn start_watching() {}

    pub(crate) fn was_asked() -> bool {
        false
    }

    pub(crate) fn was_interrupted_since_it_was_last_asked() -> bool {
        false
    }

    pub(crate) fn let_it_close() {}
}

pub(crate) mod power {
    pub(crate) fn hold_off_idle_sleep() {}

    pub(crate) fn let_the_machine_sleep_when_idle() {}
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

    pub(crate) fn stop_counting() {}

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
            can_read_sound_inputs: false,
            can_read_cameras: false,
            can_count_input: false,
            ..Environment::with_nothing_out_of_view()
        }
    }
}
