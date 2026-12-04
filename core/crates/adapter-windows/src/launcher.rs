// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::HashMap;

const MOST_ANCESTORS_SEARCHED_FOR_A_LAUNCHER: usize = 6;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ProcessAmongItsAncestors {
    pub pid_of_what_started_it: u32,
    pub created_at: Option<u64>,
    pub app: String,
    pub is_part_of_windows: bool,
    pub is_a_console_program: bool,
}

impl ProcessAmongItsAncestors {
    fn is_of_an_app_a_person_opens(&self) -> bool {
        !self.is_part_of_windows && !self.is_a_console_program
    }
}

pub(crate) fn nearest_ancestor_that_is_another_app(
    pid: u32,
    processes: &HashMap<u32, ProcessAmongItsAncestors>,
    pid_of_the_shell: Option<u32>,
) -> Option<String> {
    let mut current = processes.get(&pid)?;
    let app = &current.app;
    for _ in 0..MOST_ANCESTORS_SEARCHED_FOR_A_LAUNCHER {
        if Some(current.pid_of_what_started_it) == pid_of_the_shell {
            return None;
        }
        let parent = processes.get(&current.pid_of_what_started_it)?;
        let was_running_when_this_one_started = parent.created_at? <= current.created_at?;
        if !was_running_when_this_one_started {
            return None;
        }
        if parent.is_of_an_app_a_person_opens() && parent.app != *app {
            return Some(parent.app.clone());
        }
        current = parent;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHELL: u32 = 100;

    fn process(app: &str, started_by: u32, created_at: u64) -> ProcessAmongItsAncestors {
        ProcessAmongItsAncestors {
            pid_of_what_started_it: started_by,
            created_at: Some(created_at),
            app: app.to_string(),
            is_part_of_windows: false,
            is_a_console_program: false,
        }
    }

    fn part_of_windows(app: &str, started_by: u32, created_at: u64) -> ProcessAmongItsAncestors {
        ProcessAmongItsAncestors { is_part_of_windows: true, ..process(app, started_by, created_at) }
    }

    fn console_program(app: &str, started_by: u32, created_at: u64) -> ProcessAmongItsAncestors {
        ProcessAmongItsAncestors { is_a_console_program: true, ..process(app, started_by, created_at) }
    }

    fn running(processes: &[(u32, ProcessAmongItsAncestors)]) -> HashMap<u32, ProcessAmongItsAncestors> {
        processes.iter().cloned().collect()
    }

    fn launcher_of(pid: u32, processes: &[(u32, ProcessAmongItsAncestors)]) -> Option<String> {
        nearest_ancestor_that_is_another_app(pid, &running(processes), Some(SHELL))
    }

    #[test]
    fn an_app_opened_from_the_start_menu_the_taskbar_or_a_folder_has_no_launcher() {
        let processes = [(SHELL, part_of_windows("Windows Explorer", 1, 10)), (200, process("Editor", SHELL, 20))];
        assert_eq!(launcher_of(200, &processes), None);
    }

    #[test]
    fn an_app_started_by_another_app_has_that_app_as_its_launcher() {
        let processes = [
            (SHELL, part_of_windows("Windows Explorer", 1, 10)),
            (200, process("Editor", SHELL, 20)),
            (300, process("Assistant", 200, 30)),
        ];
        assert_eq!(launcher_of(300, &processes), Some("Editor".to_string()));
    }

    #[test]
    fn a_tool_started_through_a_command_line_of_windows_was_started_by_the_app_behind_it() {
        let processes = [
            (200, process("Editor", SHELL, 20)),
            (300, part_of_windows("Windows Command Processor", 200, 30)),
            (400, part_of_windows("Console Window Host", 300, 40)),
            (500, process("assistant", 400, 50)),
        ];
        assert_eq!(launcher_of(500, &processes), Some("Editor".to_string()));
    }

    #[test]
    fn a_tool_started_through_a_shell_or_an_interpreter_installed_outside_windows_was_started_by_the_app_behind_it() {
        let processes = [
            (200, process("Editor", SHELL, 20)),
            (300, console_program("PowerShell 7", 200, 30)),
            (400, console_program("node", 300, 40)),
            (500, process("assistant", 400, 50)),
        ];
        assert_eq!(launcher_of(500, &processes), Some("Editor".to_string()));
    }

    #[test]
    fn a_tool_run_from_a_shell_installed_outside_windows_that_a_person_opened_has_no_launcher() {
        let processes = [
            (SHELL, part_of_windows("Windows Explorer", 1, 10)),
            (300, console_program("bash", SHELL, 30)),
            (400, console_program("python", 300, 40)),
            (500, process("assistant", 400, 50)),
        ];
        assert_eq!(launcher_of(500, &processes), None);
    }

    #[test]
    fn a_helper_started_by_its_own_app_has_the_launcher_of_the_app() {
        let processes = [
            (200, process("Editor", SHELL, 20)),
            (300, process("Assistant", 200, 30)),
            (400, process("Assistant", 300, 40)),
            (500, process("Assistant", 400, 50)),
        ];
        assert_eq!(launcher_of(500, &processes), Some("Editor".to_string()));
        assert_eq!(launcher_of(200, &processes), None, "the app at the top was opened from the shell");
    }

    #[test]
    fn a_tool_run_from_a_command_line_a_person_opened_has_no_launcher() {
        let processes = [
            (SHELL, part_of_windows("Windows Explorer", 1, 10)),
            (300, part_of_windows("Windows PowerShell", SHELL, 30)),
            (500, process("assistant", 300, 50)),
        ];
        assert_eq!(launcher_of(500, &processes), None);
    }

    #[test]
    fn a_parent_that_started_after_its_child_is_another_process_that_took_the_pid() {
        let processes = [(200, process("Unrelated", SHELL, 90)), (300, process("Assistant", 200, 30))];
        assert_eq!(launcher_of(300, &processes), None);
    }

    #[test]
    fn a_parent_created_at_the_same_moment_as_its_child_is_still_its_parent() {
        let processes = [(200, process("Editor", SHELL, 30)), (300, process("Assistant", 200, 30))];
        assert_eq!(launcher_of(300, &processes), Some("Editor".to_string()));
    }

    #[test]
    fn nothing_is_said_when_the_parent_is_gone_or_a_time_of_creation_could_not_be_read() {
        assert_eq!(launcher_of(300, &[(300, process("Assistant", 200, 30))]), None, "the parent is gone");
        assert_eq!(launcher_of(300, &[]), None, "the process itself is not among those read");

        let not_dated = ProcessAmongItsAncestors { created_at: None, ..process("Editor", SHELL, 0) };
        assert_eq!(launcher_of(300, &[(200, not_dated), (300, process("Assistant", 200, 30))]), None);

        let child_not_dated = ProcessAmongItsAncestors { created_at: None, ..process("Assistant", 200, 0) };
        assert_eq!(launcher_of(300, &[(200, process("Editor", SHELL, 20)), (300, child_not_dated)]), None);
    }

    #[test]
    fn the_search_goes_six_ancestors_up_and_no_further() {
        let chain_of = |parts_of_windows_between: u32| {
            let mut processes = vec![(200, process("Editor", SHELL, 20))];
            for step in 0..parts_of_windows_between {
                processes
                    .push((201 + step, part_of_windows("Windows Command Processor", 200 + step, 21 + u64::from(step))));
            }
            processes.push((900, process("assistant", 200 + parts_of_windows_between, 90)));
            processes
        };
        assert_eq!(launcher_of(900, &chain_of(5)), Some("Editor".to_string()), "the sixth ancestor");
        assert_eq!(launcher_of(900, &chain_of(6)), None, "the seventh ancestor");
    }

    #[test]
    fn two_processes_that_name_each_other_as_parent_end_the_search() {
        let processes = [(200, process("Assistant", 300, 30)), (300, process("Assistant", 200, 30))];
        assert_eq!(launcher_of(300, &processes), None);
    }

    #[test]
    fn with_no_shell_known_the_search_still_passes_over_the_parts_of_windows() {
        let processes = [(100, part_of_windows("Windows Explorer", 1, 10)), (200, process("Editor", 100, 20))];
        assert_eq!(nearest_ancestor_that_is_another_app(200, &running(&processes), None), None);
    }
}
