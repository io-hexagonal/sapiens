// SPDX-License-Identifier: AGPL-3.0-only
const END_OF_THE_NAME_OF_A_PROGRAM_FILE: &str = ".exe";
const FOLDER_OF_TEMPORARY_FILES: &str = "temp";
const FOLDER_OF_APPS_FROM_THE_STORE: &str = "windowsapps";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct FoldersOfThisMachine {
    pub windows: Option<String>,
    pub where_apps_are_installed: Vec<String>,
}

pub(crate) fn name_of_program(description_in_the_file: Option<&str>, path: &str) -> String {
    let described = description_in_the_file.map(str::trim).filter(|description| !description.is_empty());
    described.map_or_else(|| name_of_file_without_its_ending(path), str::to_string)
}

pub(crate) fn folder_of(path: &str) -> String {
    path.rfind('\\').map_or_else(String::new, |separator| path[..separator].to_string())
}

impl FoldersOfThisMachine {
    pub fn is_part_of_windows(&self, path: &str) -> bool {
        self.windows.as_deref().is_some_and(|windows| is_inside(path, windows))
    }

    pub fn is_unusual_place(&self, path: &str) -> bool {
        let is_where_apps_are =
            self.is_part_of_windows(path) || self.where_apps_are_installed.iter().any(|folder| is_inside(path, folder));
        !is_where_apps_are || has_folder_named(path, FOLDER_OF_TEMPORARY_FILES)
    }

    pub fn may_be_signed_outside_its_own_file(&self, path: &str) -> bool {
        self.is_part_of_windows(path) || has_folder_named(path, FOLDER_OF_APPS_FROM_THE_STORE)
    }
}

fn name_of_file_without_its_ending(path: &str) -> String {
    let file = path.rsplit('\\').next().unwrap_or(path);
    let has_the_ending = file.len() > END_OF_THE_NAME_OF_A_PROGRAM_FILE.len()
        && file.to_lowercase().ends_with(END_OF_THE_NAME_OF_A_PROGRAM_FILE);
    if has_the_ending {
        file[..file.len() - END_OF_THE_NAME_OF_A_PROGRAM_FILE.len()].to_string()
    } else {
        file.to_string()
    }
}

fn is_inside(path: &str, folder: &str) -> bool {
    let folder = folder.trim_end_matches('\\').to_lowercase();
    !folder.is_empty() && path.to_lowercase().strip_prefix(&folder).is_some_and(|rest| rest.starts_with('\\'))
}

fn has_folder_named(path: &str, name: &str) -> bool {
    let mut parts: Vec<&str> = path.split('\\').collect();
    parts.pop();
    parts.iter().any(|folder| folder.eq_ignore_ascii_case(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folders() -> FoldersOfThisMachine {
        FoldersOfThisMachine {
            windows: Some(r"C:\Windows".to_string()),
            where_apps_are_installed: vec![
                r"C:\Program Files".to_string(),
                r"C:\Program Files (x86)\".to_string(),
                r"C:\Users\dana\AppData\Local".to_string(),
            ],
        }
    }

    #[test]
    fn a_program_is_named_by_the_description_in_its_file_so_that_its_helpers_share_its_name() {
        assert_eq!(
            name_of_program(Some("Google Chrome"), r"C:\Program Files\Google\Chrome\Application\chrome.exe"),
            "Google Chrome"
        );
        assert_eq!(
            name_of_program(Some("  Claude "), r"C:\Users\dana\AppData\Local\AnthropicClaude\claude.exe"),
            "Claude"
        );
    }

    #[test]
    fn a_program_with_no_description_is_named_by_its_file_without_the_ending() {
        assert_eq!(name_of_program(None, r"C:\Users\dana\.local\bin\claude.exe"), "claude");
        assert_eq!(name_of_program(Some("   "), r"C:\Tools\Helper.EXE"), "Helper");
        assert_eq!(name_of_program(None, r"C:\Tools\helper"), "helper");
        assert_eq!(name_of_program(None, ".exe"), ".exe");
    }

    #[test]
    fn a_program_that_cannot_be_opened_is_named_by_the_file_the_list_of_processes_gives_for_it() {
        assert_eq!(name_of_program(None, "Taskmgr.exe"), "Taskmgr");
        assert_eq!(name_of_program(None, "System"), "System");
    }

    #[test]
    fn the_folder_of_a_program_is_its_path_without_the_file() {
        assert_eq!(folder_of(r"C:\Tools\helper.exe"), r"C:\Tools");
        assert_eq!(folder_of("helper.exe"), "");
    }

    #[test]
    fn a_place_is_usual_inside_windows_and_the_folders_apps_are_installed_into_whatever_the_case() {
        let folders = folders();
        assert!(!folders.is_unusual_place(r"C:\Program Files\Editor\editor.exe"));
        assert!(!folders.is_unusual_place(r"c:\program files (x86)\Editor\editor.exe"));
        assert!(!folders.is_unusual_place(r"C:\Windows\System32\notepad.exe"));
        assert!(!folders.is_unusual_place(r"C:\Users\dana\AppData\Local\Programs\Editor\editor.exe"));
    }

    #[test]
    fn a_place_is_unusual_anywhere_else_and_in_a_folder_of_temporary_files() {
        let folders = folders();
        assert!(folders.is_unusual_place(r"C:\Users\dana\Downloads\helper.exe"));
        assert!(folders.is_unusual_place(r"D:\helper.exe"));
        assert!(folders.is_unusual_place(r"C:\Program Files Extra\helper.exe"), "a folder that only starts the same");
        assert!(folders.is_unusual_place(r"C:\Users\dana\AppData\Local\Temp\helper.exe"));
        assert!(
            FoldersOfThisMachine::default().is_unusual_place(r"C:\Program Files\Editor\editor.exe"),
            "no folder is known"
        );
    }

    #[test]
    fn a_part_of_windows_is_a_program_inside_the_windows_folder() {
        let folders = folders();
        assert!(folders.is_part_of_windows(r"C:\Windows\System32\svchost.exe"));
        assert!(!folders.is_part_of_windows(r"C:\WindowsTools\svchost.exe"));
        assert!(!FoldersOfThisMachine::default().is_part_of_windows(r"C:\Windows\System32\svchost.exe"));
    }

    #[test]
    fn a_program_of_windows_or_from_the_store_may_be_signed_outside_its_own_file() {
        let folders = folders();
        assert!(folders.may_be_signed_outside_its_own_file(r"C:\Windows\System32\svchost.exe"));
        assert!(folders.may_be_signed_outside_its_own_file(r"C:\Program Files\WindowsApps\Notes_1.0\Notes.exe"));
        assert!(!folders.may_be_signed_outside_its_own_file(r"C:\Program Files\Editor\editor.exe"));
    }
}
