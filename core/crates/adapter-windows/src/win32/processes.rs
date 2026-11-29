// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use sapiens_domain::{Origin, Signature};
use windows::core::PWSTR;
use windows::Win32::Foundation::FILETIME;
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Threading::{
    GetProcessTimes, OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};

use crate::program::{folder_of, name_of_program, FoldersOfThisMachine};

use super::handle::OwnedHandle;
use super::text::text_up_to_its_end;
use super::{folders, signature, version_info};

const MOST_UNITS_IN_THE_PATH_OF_A_PROGRAM: usize = 32_768;
const PROCESSOR_TICKS_IN_A_SECOND: f64 = 10_000_000.0;
const PERCENT: f64 = 100.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ProcessorTime {
    process_created_at: u64,
    ticks_used: u64,
}

#[derive(Debug)]
struct RunningProgram {
    pid: u32,
    pid_of_what_started_it: u32,
    path: String,
    processor_time: Option<ProcessorTime>,
}

#[derive(Debug)]
pub(crate) struct Processes {
    folders: FoldersOfThisMachine,
    processor_time_at_the_last_reading: HashMap<u32, ProcessorTime>,
    last_read_at: Instant,
    paths_of_app: BTreeMap<String, BTreeSet<String>>,
    app_that_started: BTreeMap<String, String>,
    signature_in_the_file_at: HashMap<String, signature::SignatureInTheFile>,
}

impl Processes {
    pub fn new() -> Self {
        Processes {
            folders: folders::of_this_machine(),
            processor_time_at_the_last_reading: HashMap::new(),
            last_read_at: Instant::now(),
            paths_of_app: BTreeMap::new(),
            app_that_started: BTreeMap::new(),
            signature_in_the_file_at: HashMap::new(),
        }
    }

    pub fn reset(&mut self) {
        self.processor_time_at_the_last_reading = processor_time_by_pid(&running_programs());
        self.last_read_at = Instant::now();
    }

    pub fn cpu_by_app(&mut self) -> BTreeMap<String, f64> {
        let programs = running_programs();
        let now = Instant::now();
        let seconds_since_the_last_reading = now.duration_since(self.last_read_at).as_secs_f64();
        let name_of_pid: HashMap<u32, String> =
            programs.iter().map(|program| (program.pid, app_name_at(&program.path))).collect();
        let mut percent_by_app: BTreeMap<String, f64> = BTreeMap::new();
        for program in &programs {
            let app = &name_of_pid[&program.pid];
            let percent = self.percent_of_one_core(program, seconds_since_the_last_reading);
            *percent_by_app.entry(app.clone()).or_default() += percent;
            self.paths_of_app.entry(app.clone()).or_default().insert(program.path.clone());
            if let Some(starter) = name_of_pid.get(&program.pid_of_what_started_it).filter(|starter| *starter != app) {
                self.app_that_started.entry(app.clone()).or_insert_with(|| starter.clone());
            }
        }
        self.processor_time_at_the_last_reading = processor_time_by_pid(&programs);
        self.last_read_at = now;
        percent_by_app
    }

    pub fn origin_of(&mut self, app: &str) -> Origin {
        let Some(paths) = self.paths_of_app.get(app).cloned() else { return Origin::default() };
        let Some(path) = paths.first() else { return Origin::default() };
        let is_in_unusual_place = self.folders.is_unusual_place(path);
        Origin {
            location: folder_of(path),
            signature: self.signature_of(path),
            is_in_unusual_place,
            launcher: self.app_that_started.get(app).cloned(),
            has_name_twin: paths.iter().any(|other| self.folders.is_unusual_place(other) != is_in_unusual_place),
            is_part_of_the_operating_system: paths.iter().all(|each| self.folders.is_part_of_windows(each)),
            icon: None,
        }
    }

    fn signature_of(&mut self, path: &str) -> Signature {
        let in_the_file =
            *self.signature_in_the_file_at.entry(path.to_string()).or_insert_with(|| signature::in_the_file(path));
        in_the_file.as_the_rules_name_it(self.folders.may_be_signed_outside_its_own_file(path))
    }

    fn percent_of_one_core(&self, program: &RunningProgram, seconds_since_the_last_reading: f64) -> f64 {
        let (Some(now), Some(earlier)) =
            (program.processor_time, self.processor_time_at_the_last_reading.get(&program.pid))
        else {
            return 0.0;
        };
        let is_the_same_process = now.process_created_at == earlier.process_created_at;
        if !is_the_same_process || seconds_since_the_last_reading <= 0.0 {
            return 0.0;
        }
        let ticks_used_since = now.ticks_used.saturating_sub(earlier.ticks_used) as f64;
        ticks_used_since / PROCESSOR_TICKS_IN_A_SECOND / seconds_since_the_last_reading * PERCENT
    }
}

pub(crate) fn app_of(pid: u32) -> Option<String> {
    let process = open(pid)?;
    path_of_the_program(&process).map(|path| app_name_at(&path))
}

fn app_name_at(path: &str) -> String {
    static NAME_OF_THE_PROGRAM_AT: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();
    let names = NAME_OF_THE_PROGRAM_AT.get_or_init(|| Mutex::new(HashMap::new()));
    let Ok(mut names) = names.lock() else {
        return name_of_program(None, path);
    };
    names
        .entry(path.to_string())
        .or_insert_with(|| name_of_program(version_info::description_in_the_file(path).as_deref(), path))
        .clone()
}

fn processor_time_by_pid(programs: &[RunningProgram]) -> HashMap<u32, ProcessorTime> {
    programs.iter().filter_map(|program| program.processor_time.map(|time| (program.pid, time))).collect()
}

fn running_programs() -> Vec<RunningProgram> {
    listed_processes()
        .into_iter()
        .filter_map(|(pid, pid_of_what_started_it)| {
            let process = open(pid)?;
            let path = path_of_the_program(&process)?;
            Some(RunningProgram { pid, pid_of_what_started_it, path, processor_time: processor_time_of(&process) })
        })
        .collect()
}

fn listed_processes() -> Vec<(u32, u32)> {
    // SAFETY: the call takes two numbers by value and answers with a handle or an error.
    let Ok(snapshot) = (unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }) else { return Vec::new() };
    let snapshot = OwnedHandle(snapshot);
    let mut entry = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
    let mut listed = Vec::new();
    // SAFETY: the snapshot is open until this function returns, and the entry states its own size.
    let mut has_an_entry = unsafe { Process32FirstW(snapshot.0, &raw mut entry) }.is_ok();
    while has_an_entry {
        listed.push((entry.th32ProcessID, entry.th32ParentProcessID));
        // SAFETY: as for the first entry.
        has_an_entry = unsafe { Process32NextW(snapshot.0, &raw mut entry) }.is_ok();
    }
    listed
}

fn open(pid: u32) -> Option<OwnedHandle> {
    // SAFETY: the call takes three values and answers with a handle, which the result then owns, or an error.
    unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok().map(OwnedHandle)
}

fn path_of_the_program(process: &OwnedHandle) -> Option<String> {
    let mut path = vec![0u16; MOST_UNITS_IN_THE_PATH_OF_A_PROGRAM];
    let mut units = path.len() as u32;
    // SAFETY: the process is open while it is borrowed, and the call is given the length of the path it writes to.
    unsafe { QueryFullProcessImageNameW(process.0, PROCESS_NAME_WIN32, PWSTR(path.as_mut_ptr()), &raw mut units) }
        .ok()?;
    let path = text_up_to_its_end(&path[..(units as usize).min(path.len())]);
    (!path.is_empty()).then_some(path)
}

fn processor_time_of(process: &OwnedHandle) -> Option<ProcessorTime> {
    let (mut created, mut exited, mut in_the_kernel, mut in_the_program) =
        (FILETIME::default(), FILETIME::default(), FILETIME::default(), FILETIME::default());
    // SAFETY: the process is open while it is borrowed, and the four times are written to values that live until
    // the call returns.
    unsafe {
        GetProcessTimes(process.0, &raw mut created, &raw mut exited, &raw mut in_the_kernel, &raw mut in_the_program)
    }
    .ok()?;
    Some(ProcessorTime {
        process_created_at: ticks(created),
        ticks_used: ticks(in_the_kernel).saturating_add(ticks(in_the_program)),
    })
}

fn ticks(time: FILETIME) -> u64 {
    (u64::from(time.dwHighDateTime) << 32) | u64::from(time.dwLowDateTime)
}
