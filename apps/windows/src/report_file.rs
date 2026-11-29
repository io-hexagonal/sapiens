// SPDX-License-Identifier: AGPL-3.0-only
use std::path::{Path, PathBuf};

const END_OF_THE_NAME_OF_A_SEALED_REPORT: &str = ".sapiens";
const STAND_IN_FOR_A_CHARACTER_A_FILE_NAME_CANNOT_HOLD: char = '-';
const CHARACTERS_A_FILE_NAME_CANNOT_HOLD: &str = "<>:\"/\\|?*";
const MOST_UNITS_IN_A_FILE_NAME: usize = 255;
const CHARACTERS_OF_A_DATE: usize = 10;
const VARIABLE_NAMING_WHERE_AN_APP_KEEPS_ITS_FILES: &str = "LOCALAPPDATA";
const FOLDERS_OF_THE_REPORTS: [&str; 2] = ["Sapiens", "Sessions"];

pub fn name(title: &str, started_at: &str) -> String {
    let date: String = started_at.chars().take(CHARACTERS_OF_A_DATE).collect();
    let after_the_title = format!(" {date}{END_OF_THE_NAME_OF_A_SEALED_REPORT}");
    let mut title_that_fits: String = title
        .chars()
        .map(|character| {
            if may_be_in_a_file_name(character) {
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

pub fn folder() -> PathBuf {
    let kept_by_apps =
        std::env::var_os(VARIABLE_NAMING_WHERE_AN_APP_KEEPS_ITS_FILES).filter(|folder| !folder.is_empty());
    let mut folder = kept_by_apps.map_or_else(|| PathBuf::from("."), PathBuf::from);
    folder.extend(FOLDERS_OF_THE_REPORTS);
    folder
}

/// # Errors
/// Says why the folder could not be made or the file could not be written.
pub fn save(sealed_report: &[u8], folder: &Path, name: &str) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(folder)?;
    let file = folder.join(name);
    std::fs::write(&file, sealed_report)?;
    Ok(file)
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

    #[test]
    fn a_report_is_named_by_its_title_and_the_day_it_started() {
        assert_eq!(
            name("Senior engineer interview", "2026-12-04T10:02:11Z"),
            "Senior engineer interview 2026-12-04.sapiens"
        );
    }

    #[test]
    fn a_character_a_file_name_cannot_hold_is_replaced() {
        assert_eq!(name("Front/back: \"lead\"?\t", "2026-12-04T10:02:11Z"), "Front-back- -lead--- 2026-12-04.sapiens");
    }

    #[test]
    fn a_title_too_long_for_a_file_name_is_cut_and_the_date_and_ending_are_kept() {
        let named = name(&"é".repeat(400), "2026-12-04T10:02:11Z");
        assert_eq!(units_of(&named), MOST_UNITS_IN_A_FILE_NAME);
        assert!(named.ends_with(" 2026-12-04.sapiens"));
    }

    #[test]
    fn a_report_is_written_into_its_folder_which_is_made_if_it_is_missing() {
        let folder = std::env::temp_dir().join(format!("sapiens-report-file-{}", std::process::id())).join("Sessions");
        let file = save(&[1, 2, 3], &folder, "Interview 2026-12-04.sapiens").unwrap();
        assert_eq!(std::fs::read(&file).unwrap(), [1, 2, 3]);
        std::fs::remove_dir_all(folder.parent().unwrap()).unwrap();
    }
}
