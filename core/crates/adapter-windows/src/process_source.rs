// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::{BTreeMap, HashMap};
use std::time::Instant;

use sapiens_domain::Origin;
use sapiens_ports::driven::ProcessSource;

use crate::launcher::{nearest_ancestor_that_is_another_app, ProcessAmongItsAncestors};
use crate::machine::processes as this_machine;
use crate::processor_share::{percent_of_one_core, ProcessorTime};
use crate::program::FoldersOfThisMachine;
use crate::program_file::is_a_console_program_at;
use crate::programs_of_apps::ProgramsOfApps;
use crate::signature_in_the_file::SignatureInTheFile;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RunningProcess {
    pub pid: u32,
    pub pid_of_what_started_it: u32,
    pub path: String,
    pub processor_time: Option<ProcessorTime>,
}

pub(crate) trait ReadingOfProcesses {
    fn running_processes(&mut self) -> Vec<RunningProcess>;
    fn pid_of_the_shell(&mut self) -> Option<u32>;
    fn app_name_at(&mut self, path: &str) -> String;
    fn is_a_console_program_at(&mut self, path: &str) -> bool;
    fn signature_in_the_file_at(&mut self, path: &str) -> SignatureInTheFile;
}

#[derive(Debug)]
struct ThisMachine;

impl ReadingOfProcesses for ThisMachine {
    fn running_processes(&mut self) -> Vec<RunningProcess> {
        this_machine::running_processes()
    }

    fn pid_of_the_shell(&mut self) -> Option<u32> {
        this_machine::pid_of_the_shell()
    }

    fn app_name_at(&mut self, path: &str) -> String {
        this_machine::app_name_at(path)
    }

    fn is_a_console_program_at(&mut self, path: &str) -> bool {
        is_a_console_program_at(path)
    }

    fn signature_in_the_file_at(&mut self, path: &str) -> SignatureInTheFile {
        this_machine::signature_in_the_file_at(path)
    }
}

#[derive(Debug)]
pub struct WindowsProcessSource {
    processes: ProcessesOfTheSession<ThisMachine>,
}

impl WindowsProcessSource {
    pub fn new() -> Self {
        WindowsProcessSource {
            processes: ProcessesOfTheSession::new(ThisMachine, this_machine::folders_of_this_machine(), Instant::now()),
        }
    }
}

impl Default for WindowsProcessSource {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcessSource for WindowsProcessSource {
    fn reset(&mut self) {
        self.processes.reset(Instant::now());
    }

    fn cpu_by_app(&mut self) -> BTreeMap<String, f64> {
        self.processes.cpu_by_app(Instant::now())
    }

    fn origin_of(&mut self, app: &str) -> Origin {
        self.processes.origin_of(app)
    }
}

#[derive(Debug)]
struct ProcessesOfTheSession<M> {
    machine: M,
    folders: FoldersOfThisMachine,
    processor_time_at_the_last_reading: HashMap<u32, ProcessorTime>,
    last_read_at: Instant,
    programs_of_apps: ProgramsOfApps,
    signature_in_the_file_at: HashMap<String, SignatureInTheFile>,
    is_a_console_program_at: HashMap<String, bool>,
}

impl<M: ReadingOfProcesses> ProcessesOfTheSession<M> {
    fn new(machine: M, folders: FoldersOfThisMachine, now: Instant) -> Self {
        ProcessesOfTheSession {
            machine,
            folders,
            processor_time_at_the_last_reading: HashMap::new(),
            last_read_at: now,
            programs_of_apps: ProgramsOfApps::default(),
            signature_in_the_file_at: HashMap::new(),
            is_a_console_program_at: HashMap::new(),
        }
    }

    fn reset(&mut self, now: Instant) {
        self.programs_of_apps.forget_every_program();
        self.processor_time_at_the_last_reading = processor_time_by_pid(&self.machine.running_processes());
        self.last_read_at = now;
    }

    fn cpu_by_app(&mut self, now: Instant) -> BTreeMap<String, f64> {
        let processes = self.machine.running_processes();
        let seconds_since_the_last_reading = now.saturating_duration_since(self.last_read_at).as_secs_f64();
        let among_its_ancestors: HashMap<u32, ProcessAmongItsAncestors> =
            processes.iter().map(|process| (process.pid, self.among_its_ancestors(process))).collect();
        let pid_of_the_shell = self.machine.pid_of_the_shell();
        let mut percent_by_app: BTreeMap<String, f64> = BTreeMap::new();
        for process in &processes {
            let app = &among_its_ancestors[&process.pid].app;
            let percent = percent_of_one_core(
                process.processor_time,
                self.processor_time_at_the_last_reading.get(&process.pid).copied(),
                seconds_since_the_last_reading,
            );
            *percent_by_app.entry(app.clone()).or_default() += percent;
            self.programs_of_apps.saw(app, &process.path);
            if !self.programs_of_apps.has_a_launcher_of(app) {
                if let Some(launcher) =
                    nearest_ancestor_that_is_another_app(process.pid, &among_its_ancestors, pid_of_the_shell)
                {
                    self.programs_of_apps.saw_what_started(app, &launcher);
                }
            }
        }
        self.processor_time_at_the_last_reading = processor_time_by_pid(&processes);
        self.last_read_at = now;
        percent_by_app
    }

    fn origin_of(&mut self, app: &str) -> Origin {
        let (machine, signature_in_the_file_at) = (&mut self.machine, &mut self.signature_in_the_file_at);
        self.programs_of_apps.origin_of(app, &self.folders, |path| {
            *signature_in_the_file_at.entry(path.to_string()).or_insert_with(|| machine.signature_in_the_file_at(path))
        })
    }

    fn among_its_ancestors(&mut self, process: &RunningProcess) -> ProcessAmongItsAncestors {
        let machine = &mut self.machine;
        let is_a_console_program = *self
            .is_a_console_program_at
            .entry(process.path.clone())
            .or_insert_with(|| machine.is_a_console_program_at(&process.path));
        ProcessAmongItsAncestors {
            pid_of_what_started_it: process.pid_of_what_started_it,
            created_at: process.processor_time.map(|time| time.process_created_at),
            app: self.machine.app_name_at(&process.path),
            is_part_of_windows: self.folders.is_part_of_windows(&process.path),
            is_a_console_program,
        }
    }
}

fn processor_time_by_pid(processes: &[RunningProcess]) -> HashMap<u32, ProcessorTime> {
    processes.iter().filter_map(|process| process.processor_time.map(|time| (process.pid, time))).collect()
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::program::name_of_program;

    const SHELL: u32 = 100;
    const A_SECOND_OF_ONE_CORE: u64 = 10_000_000;
    const EDITOR: &str = r"C:\Program Files\Editor\editor.exe";
    const HELPER_OF_THE_EDITOR: &str = r"C:\Program Files\Editor\editor-helper.exe";
    const POWERSHELL: &str = r"C:\Program Files\PowerShell\7\pwsh.exe";
    const ASSISTANT: &str = r"C:\Users\dana\AppData\Local\Assistant\assistant.exe";
    const EXPLORER: &str = r"C:\Windows\explorer.exe";

    #[derive(Debug, Default)]
    struct Machine {
        processes: Vec<RunningProcess>,
        console_programs: Vec<&'static str>,
        files_whose_signature_was_read: Vec<String>,
    }

    impl ReadingOfProcesses for Machine {
        fn running_processes(&mut self) -> Vec<RunningProcess> {
            self.processes.clone()
        }

        fn pid_of_the_shell(&mut self) -> Option<u32> {
            Some(SHELL)
        }

        fn app_name_at(&mut self, path: &str) -> String {
            let named_by_its_description = path == HELPER_OF_THE_EDITOR;
            name_of_program(named_by_its_description.then_some("editor"), path)
        }

        fn is_a_console_program_at(&mut self, path: &str) -> bool {
            self.console_programs.contains(&path)
        }

        fn signature_in_the_file_at(&mut self, path: &str) -> SignatureInTheFile {
            self.files_whose_signature_was_read.push(path.to_string());
            SignatureInTheFile::OfATrustedDeveloper
        }
    }

    fn running(pid: u32, started_by: u32, path: &str, created_at: u64, ticks_used: u64) -> RunningProcess {
        RunningProcess {
            pid,
            pid_of_what_started_it: started_by,
            path: path.to_string(),
            processor_time: Some(ProcessorTime { process_created_at: created_at, ticks_used }),
        }
    }

    fn folders() -> FoldersOfThisMachine {
        FoldersOfThisMachine {
            windows: Some(r"C:\Windows".to_string()),
            where_apps_are_installed: vec![r"C:\Program Files".to_string()],
        }
    }

    fn session_on(machine: Machine, started_at: Instant) -> ProcessesOfTheSession<Machine> {
        let mut session = ProcessesOfTheSession::new(machine, folders(), started_at);
        session.reset(started_at);
        session
    }

    #[test]
    fn the_processor_use_of_every_process_of_an_app_is_added_on_its_row_since_the_last_reading() {
        let started_at = Instant::now();
        let mut session = session_on(
            Machine {
                processes: vec![
                    running(SHELL, 1, EXPLORER, 10, 0),
                    running(200, SHELL, EDITOR, 20, 0),
                    running(201, 200, HELPER_OF_THE_EDITOR, 21, 0),
                ],
                ..Machine::default()
            },
            started_at,
        );
        session.machine.processes = vec![
            running(SHELL, 1, EXPLORER, 10, 0),
            running(200, SHELL, EDITOR, 20, A_SECOND_OF_ONE_CORE / 2),
            running(201, 200, HELPER_OF_THE_EDITOR, 21, A_SECOND_OF_ONE_CORE),
        ];

        let percent_by_app = session.cpu_by_app(started_at + Duration::from_secs(1));

        assert_eq!(percent_by_app.keys().collect::<Vec<_>>(), ["editor", "explorer"]);
        assert!((percent_by_app["editor"] - 150.0).abs() < 1e-9);
        assert!(percent_by_app["explorer"].abs() < 1e-9);
    }

    #[test]
    fn what_a_process_used_before_the_session_is_not_counted_in_its_first_second() {
        let started_at = Instant::now();
        let mut session = session_on(
            Machine {
                processes: vec![running(200, SHELL, EDITOR, 20, 50 * A_SECOND_OF_ONE_CORE)],
                ..Machine::default()
            },
            started_at,
        );
        let percent_by_app = session.cpu_by_app(started_at + Duration::from_secs(1));
        assert!(percent_by_app["editor"].abs() < 1e-9);
    }

    #[test]
    fn a_tool_started_through_a_shell_installed_outside_windows_has_the_app_behind_the_shell_as_its_launcher() {
        let started_at = Instant::now();
        let mut session = session_on(
            Machine {
                processes: vec![
                    running(200, SHELL, EDITOR, 20, 0),
                    running(300, 200, POWERSHELL, 30, 0),
                    running(400, 300, ASSISTANT, 40, 0),
                ],
                console_programs: vec![POWERSHELL],
                ..Machine::default()
            },
            started_at,
        );
        session.cpu_by_app(started_at + Duration::from_secs(1));

        assert_eq!(session.origin_of("assistant").launcher, Some("editor".to_string()));
        assert_eq!(session.origin_of("pwsh").launcher, Some("editor".to_string()));
        assert_eq!(session.origin_of("editor").launcher, None, "opened from the shell");
    }

    #[test]
    fn resetting_forgets_the_programs_and_the_launchers_seen_before_the_session() {
        let started_at = Instant::now();
        let mut session = session_on(
            Machine {
                processes: vec![running(200, SHELL, EDITOR, 20, 0), running(400, 200, ASSISTANT, 40, 0)],
                ..Machine::default()
            },
            started_at,
        );
        session.cpu_by_app(started_at + Duration::from_secs(1));
        assert_eq!(session.origin_of("assistant").launcher, Some("editor".to_string()));

        session.machine.processes = Vec::new();
        session.reset(started_at + Duration::from_secs(2));

        assert_eq!(session.origin_of("assistant"), Origin::default());
    }

    #[test]
    fn the_signature_of_a_file_is_read_once_and_kept() {
        let started_at = Instant::now();
        let mut session = session_on(
            Machine { processes: vec![running(200, SHELL, EDITOR, 20, 0)], ..Machine::default() },
            started_at,
        );
        session.cpu_by_app(started_at + Duration::from_secs(1));
        session.origin_of("editor");
        session.reset(started_at + Duration::from_secs(2));
        session.cpu_by_app(started_at + Duration::from_secs(3));
        session.origin_of("editor");

        assert_eq!(session.machine.files_whose_signature_was_read, [EDITOR]);
    }
}
