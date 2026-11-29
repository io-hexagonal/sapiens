// SPDX-License-Identifier: AGPL-3.0-only
use windows::Win32::System::SystemInformation::GetWindowsDirectoryW;

use crate::program::FoldersOfThisMachine;

use super::text::text_up_to_its_end;

const VARIABLES_NAMING_WHERE_APPS_ARE_INSTALLED: &[&str] =
    &["ProgramFiles", "ProgramFiles(x86)", "ProgramW6432", "ProgramData", "LOCALAPPDATA", "APPDATA"];
const MOST_UNITS_IN_A_PATH: usize = 260;

pub(super) fn of_this_machine() -> FoldersOfThisMachine {
    FoldersOfThisMachine {
        windows: windows_folder(),
        where_apps_are_installed: VARIABLES_NAMING_WHERE_APPS_ARE_INSTALLED
            .iter()
            .filter_map(|variable| std::env::var(variable).ok())
            .filter(|folder| !folder.is_empty())
            .collect(),
    }
}

fn windows_folder() -> Option<String> {
    let mut folder = [0u16; MOST_UNITS_IN_A_PATH];
    // SAFETY: the call is given the slice and writes no further than its length.
    let units_written = unsafe { GetWindowsDirectoryW(Some(&mut folder)) } as usize;
    (units_written > 0 && units_written < folder.len()).then(|| text_up_to_its_end(&folder))
}
