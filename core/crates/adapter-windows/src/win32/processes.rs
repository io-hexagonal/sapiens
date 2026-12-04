// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use windows::core::PWSTR;
use windows::Win32::Foundation::FILETIME;
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Threading::{
    GetProcessTimes, OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};

use crate::processor_share::ProcessorTime;
use crate::program::{name_of_program, FoldersOfThisMachine};
use crate::running_process::RunningProcess;
use crate::signature_in_the_file::SignatureInTheFile;

use super::handle::OwnedHandle;
use super::text::text_up_to_its_end;
use super::{folders, signature, version_info};

const MOST_UNITS_IN_THE_PATH_OF_A_PROGRAM: usize = 32_768;
const PID_OF_NO_PROCESS: u32 = 0;

#[derive(Debug)]
struct ListedProcess {
    pid: u32,
    pid_of_what_started_it: u32,
    name_of_its_file: String,
}

pub(crate) fn running_processes() -> Vec<RunningProcess> {
    listed_processes()
        .into_iter()
        .filter_map(|listed| {
            let process = open(listed.pid)?;
            let path = path_of_the_program(&process)?;
            Some(RunningProcess {
                pid: listed.pid,
                pid_of_what_started_it: listed.pid_of_what_started_it,
                path,
                processor_time: processor_time_of(&process),
            })
        })
        .collect()
}

pub(crate) fn pid_of_the_shell() -> Option<u32> {
    super::windows::pid_of_the_shell()
}

pub(crate) fn folders_of_this_machine() -> FoldersOfThisMachine {
    folders::of_this_machine()
}

pub(crate) fn signature_in_the_file_at(path: &str) -> SignatureInTheFile {
    signature::in_the_file(path)
}

pub(crate) fn app_of(pid: u32) -> Option<String> {
    if pid == PID_OF_NO_PROCESS {
        return None;
    }
    app_of_the_process_opened(pid).or_else(|| app_named_by_the_list_of_processes(pid))
}

pub(crate) fn app_name_at(path: &str) -> String {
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

fn app_of_the_process_opened(pid: u32) -> Option<String> {
    let process = open(pid)?;
    path_of_the_program(&process).map(|path| app_name_at(&path))
}

fn app_named_by_the_list_of_processes(pid: u32) -> Option<String> {
    listed_processes()
        .into_iter()
        .find(|listed| listed.pid == pid)
        .map(|listed| name_of_program(None, &listed.name_of_its_file))
        .filter(|name| !name.is_empty())
}

fn listed_processes() -> Vec<ListedProcess> {
    // SAFETY: the call takes two numbers by value and answers with a handle or an error.
    let Ok(snapshot) = (unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }) else { return Vec::new() };
    let snapshot = OwnedHandle(snapshot);
    let mut entry = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
    let mut listed = Vec::new();
    // SAFETY: the snapshot is open until this function returns, and the entry states its own size.
    let mut has_an_entry = unsafe { Process32FirstW(snapshot.0, &raw mut entry) }.is_ok();
    while has_an_entry {
        listed.push(ListedProcess {
            pid: entry.th32ProcessID,
            pid_of_what_started_it: entry.th32ParentProcessID,
            name_of_its_file: text_up_to_its_end(&entry.szExeFile),
        });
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
