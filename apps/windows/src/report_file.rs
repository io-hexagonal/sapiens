// SPDX-License-Identifier: AGPL-3.0-only
use std::ffi::OsString;
use std::fs::{File, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use sapiens_domain::UtcTimestamp;

const END_OF_THE_NAME_OF_A_SEALED_REPORT: &str = ".sapiens";
const STAND_IN_FOR_A_CHARACTER_A_FILE_NAME_CANNOT_HOLD: char = '-';
const MARK_THAT_HIDES_A_FILE: char = '.';
const CHARACTERS_A_FILE_NAME_CANNOT_HOLD: &str = "<>:\"/\\|?*";
const MOST_UNITS_IN_A_FILE_NAME: usize = 255;
const NAME_OF_A_REPORT_WHILE_IT_IS_WRITTEN: &str = "Report being saved";
const END_OF_THE_NAME_OF_A_REPORT_WHILE_IT_IS_WRITTEN: &str = ".part";
const MOST_NAMES_TRIED_FOR_A_REPORT_WHILE_IT_IS_WRITTEN: usize = 100;
const VARIABLE_NAMING_WHERE_AN_APP_KEEPS_ITS_FILES: &str = "LOCALAPPDATA";
const FOLDERS_OF_THE_REPORTS: [&str; 2] = ["Sapiens", "Reports"];

pub fn name(title: &str, started_at: &UtcTimestamp) -> String {
    name_at_its_place(title, started_at, 1)
}

pub fn name_at_its_place(
    title: &str,
    started_at: &UtcTimestamp,
    place_among_reports_of_the_same_name: usize,
) -> String {
    let place_after_the_first = match place_among_reports_of_the_same_name {
        0 | 1 => String::new(),
        place => format!(" {place}"),
    };
    let after_the_title = format!(" {}{place_after_the_first}{END_OF_THE_NAME_OF_A_SEALED_REPORT}", started_at.date());
    let mut title_that_fits: String = title
        .chars()
        .enumerate()
        .map(|(place, character)| {
            if may_be_in_a_file_name(character) && !(place == 0 && character == MARK_THAT_HIDES_A_FILE) {
                character
            } else {
                STAND_IN_FOR_A_CHARACTER_A_FILE_NAME_CANNOT_HOLD
            }
        })
        .collect();
    while !title_that_fits.is_empty()
        && units_of(&title_that_fits) + units_of(&after_the_title) > MOST_UNITS_IN_A_FILE_NAME
    {
        title_that_fits.pop();
    }
    format!("{title_that_fits}{after_the_title}")
}

pub fn folders_to_try() -> Vec<PathBuf> {
    folders_to_try_given(std::env::var_os(VARIABLE_NAMING_WHERE_AN_APP_KEEPS_ITS_FILES), std::env::current_dir().ok())
}

pub fn folders_to_try_given(kept_by_apps: Option<OsString>, folder_it_was_opened_in: Option<PathBuf>) -> Vec<PathBuf> {
    let of_the_reports = kept_by_apps.filter(|folder| !folder.is_empty()).map(|folder| {
        let mut folder = PathBuf::from(folder);
        folder.extend(FOLDERS_OF_THE_REPORTS);
        folder
    });
    of_the_reports.into_iter().chain(folder_it_was_opened_in).collect()
}

/// # Errors
/// Says why the folder could not be made or the file could not be written.
pub fn save(sealed_report: &[u8], folder: &Path, title: &str, started_at: &UtcTimestamp) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(folder)?;
    let (file_while_it_is_written, mut written) = a_file_no_other_writer_has(folder)?;
    let saved = written.write_all(sealed_report).and_then(|()| written.sync_all());
    drop(written);
    let saved = saved
        .and_then(|()| moved_to_a_name_no_earlier_report_has(&file_while_it_is_written, folder, title, started_at));
    if saved.is_err() {
        let _ = std::fs::remove_file(&file_while_it_is_written);
    }
    saved
}

fn a_file_no_other_writer_has(folder: &Path) -> std::io::Result<(PathBuf, File)> {
    for attempt in 1..=MOST_NAMES_TRIED_FOR_A_REPORT_WHILE_IT_IS_WRITTEN {
        let file = folder.join(format!(
            "{NAME_OF_A_REPORT_WHILE_IT_IS_WRITTEN} {} {attempt}{END_OF_THE_NAME_OF_A_REPORT_WHILE_IT_IS_WRITTEN}",
            std::process::id()
        ));
        match OpenOptions::new().write(true).create_new(true).open(&file) {
            Ok(written) => return Ok((file, written)),
            Err(refusal) if refusal.kind() == ErrorKind::AlreadyExists => {}
            Err(refusal) => return Err(refusal),
        }
    }
    Err(std::io::Error::from(ErrorKind::AlreadyExists))
}

fn moved_to_a_name_no_earlier_report_has(
    file_while_it_is_written: &Path,
    folder: &Path,
    title: &str,
    started_at: &UtcTimestamp,
) -> std::io::Result<PathBuf> {
    for place in 1.. {
        let file = folder.join(name_at_its_place(title, started_at, place));
        match OpenOptions::new().write(true).create_new(true).open(&file) {
            Ok(name_kept_for_the_report) => {
                drop(name_kept_for_the_report);
                return match std::fs::rename(file_while_it_is_written, &file) {
                    Ok(()) => Ok(file),
                    Err(refusal) => {
                        let _ = std::fs::remove_file(&file);
                        Err(refusal)
                    }
                };
            }
            Err(refusal) if refusal.kind() == ErrorKind::AlreadyExists || file.try_exists().unwrap_or(false) => {}
            Err(refusal) => return Err(refusal),
        }
    }
    Err(std::io::Error::from(ErrorKind::AlreadyExists))
}

fn may_be_in_a_file_name(character: char) -> bool {
    !character.is_control() && !CHARACTERS_A_FILE_NAME_CANNOT_HOLD.contains(character)
}

fn units_of(text: &str) -> usize {
    text.encode_utf16().count()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn started_at() -> UtcTimestamp {
        UtcTimestamp::try_from("2026-12-04T10:02:11Z").unwrap()
    }

    fn folder_for_a_test(named: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("sapiens-report-file-{named}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        folder
    }

    #[test]
    fn a_report_is_named_by_its_title_and_the_day_it_started() {
        assert_eq!(name("Senior engineer interview", &started_at()), "Senior engineer interview 2026-12-04.sapiens");
    }

    #[test]
    fn a_character_a_file_name_cannot_hold_is_replaced() {
        assert_eq!(name("Front/back: \"lead\"?\t", &started_at()), "Front-back- -lead--- 2026-12-04.sapiens");
    }

    #[test]
    fn a_title_that_starts_with_a_dot_does_not_name_a_hidden_file_and_a_later_dot_is_kept() {
        assert_eq!(name(".NET developer", &started_at()), "-NET developer 2026-12-04.sapiens");
        assert_eq!(name("Node.js .NET", &started_at()), "Node.js .NET 2026-12-04.sapiens");
    }

    #[test]
    fn a_title_too_long_for_a_file_name_is_cut_and_the_date_and_ending_are_kept() {
        let named = name(&"é".repeat(400), &started_at());
        assert_eq!(units_of(&named), MOST_UNITS_IN_A_FILE_NAME);
        assert!(named.ends_with(" 2026-12-04.sapiens"));
        let second = name_at_its_place(&"é".repeat(400), &started_at(), 2);
        assert_eq!(units_of(&second), MOST_UNITS_IN_A_FILE_NAME);
        assert!(second.ends_with(" 2026-12-04 2.sapiens"));
    }

    #[test]
    fn a_report_is_written_into_its_folder_which_is_made_if_it_is_missing() {
        let folder = folder_for_a_test("missing").join("Reports");
        let file = save(&[1, 2, 3], &folder, "Interview", &started_at()).unwrap();
        assert_eq!(file, folder.join("Interview 2026-12-04.sapiens"));
        assert_eq!(std::fs::read(&file).unwrap(), [1, 2, 3]);
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1, "nothing is left of the name it was written under");
        std::fs::remove_dir_all(folder.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_later_report_of_the_same_title_and_day_is_saved_beside_the_earlier_one_and_replaces_nothing() {
        let folder = folder_for_a_test("later");
        let first = save(&[1], &folder, "Interview", &started_at()).unwrap();
        let second = save(&[2], &folder, "Interview", &started_at()).unwrap();
        let third = save(&[3], &folder, "Interview", &started_at()).unwrap();
        assert_eq!(second, folder.join("Interview 2026-12-04 2.sapiens"));
        assert_eq!(third, folder.join("Interview 2026-12-04 3.sapiens"));
        assert_eq!(std::fs::read(first).unwrap(), [1]);
        assert_eq!(std::fs::read(second).unwrap(), [2]);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_file_another_writer_left_under_the_name_a_report_is_written_in_is_left_as_it_is() {
        let folder = folder_for_a_test("another-writer");
        std::fs::create_dir_all(&folder).unwrap();
        let left_by_another_writer = [
            folder.join("Report being saved.part"),
            folder.join(format!("Report being saved {} 1.part", std::process::id())),
        ];
        for file in &left_by_another_writer {
            std::fs::write(file, b"another writer's").unwrap();
        }
        let file = save(&[1, 2, 3], &folder, "Interview", &started_at()).unwrap();
        assert_eq!(std::fs::read(&file).unwrap(), [1, 2, 3]);
        for file in &left_by_another_writer {
            assert_eq!(std::fs::read(file).unwrap(), b"another writer's");
        }
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 3, "nothing else is left of the report's writing");
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_name_taken_by_a_folder_is_passed_over_like_one_taken_by_a_report() {
        let folder = folder_for_a_test("a-folder-of-that-name");
        std::fs::create_dir_all(folder.join("Interview 2026-12-04.sapiens")).unwrap();
        let file = save(&[1], &folder, "Interview", &started_at()).unwrap();
        assert_eq!(file, folder.join("Interview 2026-12-04 2.sapiens"));
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_report_that_cannot_be_written_into_a_folder_says_so_and_leaves_nothing_there() {
        let folder = folder_for_a_test("not-a-folder");
        std::fs::write(&folder, b"a file where the folder would be").unwrap();
        assert!(save(&[1], &folder, "Interview", &started_at()).is_err());
        std::fs::remove_file(folder).unwrap();
    }

    #[test]
    fn a_report_is_saved_where_apps_keep_their_files_and_failing_that_where_the_host_was_opened() {
        let kept_by_apps = PathBuf::from("kept-by-apps");
        let opened_in = PathBuf::from("opened-in");
        assert_eq!(
            folders_to_try_given(Some(kept_by_apps.clone().into_os_string()), Some(opened_in.clone())),
            [kept_by_apps.join("Sapiens").join("Reports"), opened_in.clone()]
        );
        assert_eq!(folders_to_try_given(None, Some(opened_in.clone())), std::slice::from_ref(&opened_in));
        assert_eq!(folders_to_try_given(Some(OsString::new()), Some(opened_in.clone())), [opened_in]);
        assert_eq!(folders_to_try_given(None, None), Vec::<PathBuf>::new());
    }
}
