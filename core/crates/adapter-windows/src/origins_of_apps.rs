// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::{BTreeMap, BTreeSet};

use sapiens_domain::Origin;

use crate::program::{folder_of, FoldersOfThisMachine};
use crate::signature_in_the_file::SignatureInTheFile;

#[derive(Debug, Default)]
pub(crate) struct OriginsOfApps {
    paths_by_app: BTreeMap<String, BTreeSet<String>>,
    launcher_by_app: BTreeMap<String, String>,
}

impl OriginsOfApps {
    pub fn remember_program(&mut self, app: &str, path: &str) {
        self.paths_by_app.entry(app.to_string()).or_default().insert(path.to_string());
    }

    pub fn remember_launcher(&mut self, app: &str, launcher: &str) {
        self.launcher_by_app.entry(app.to_string()).or_insert_with(|| launcher.to_string());
    }

    pub fn has_a_launcher_of(&self, app: &str) -> bool {
        self.launcher_by_app.contains_key(app)
    }

    pub fn forget_every_program(&mut self) {
        self.paths_by_app.clear();
        self.launcher_by_app.clear();
    }

    pub fn origin_of(
        &self,
        app: &str,
        folders: &FoldersOfThisMachine,
        signature_in_the_file_at: impl FnOnce(&str) -> SignatureInTheFile,
    ) -> Origin {
        let Some(paths) = self.paths_by_app.get(app) else { return Origin::default() };
        let Some(path) = paths.first() else { return Origin::default() };
        let is_in_unusual_place = folders.is_unusual_place(path);
        Origin {
            location: folder_of(path),
            signature: signature_in_the_file_at(path)
                .as_the_rules_name_it(folders.may_be_signed_outside_its_own_file(path)),
            is_in_unusual_place,
            launcher: self.launcher_by_app.get(app).cloned(),
            has_name_twin: paths.iter().any(|other| folders.is_unusual_place(other) != is_in_unusual_place),
            is_part_of_the_operating_system: paths.iter().all(|each| folders.is_part_of_windows(each)),
            icon: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use sapiens_domain::Signature;

    use super::*;

    const INSTALLED: &str = r"C:\Program Files\Editor\editor.exe";
    const HELPER_OF_THE_INSTALLED: &str = r"C:\Program Files\Editor\resources\helper.exe";
    const DOWNLOADED: &str = r"C:\Users\dana\Downloads\editor.exe";
    const OF_WINDOWS: &str = r"C:\Windows\System32\svchost.exe";

    fn folders() -> FoldersOfThisMachine {
        FoldersOfThisMachine {
            windows: Some(r"C:\Windows".to_string()),
            where_apps_are_installed: vec![r"C:\Program Files".to_string()],
        }
    }

    fn seen(app: &str, paths: &[&str]) -> OriginsOfApps {
        let mut programs = OriginsOfApps::default();
        for path in paths {
            programs.remember_program(app, path);
        }
        programs
    }

    fn origin_of(programs: &OriginsOfApps, app: &str) -> Origin {
        programs.origin_of(app, &folders(), |_| SignatureInTheFile::OfATrustedDeveloper)
    }

    #[test]
    fn an_app_no_program_was_seen_under_has_an_origin_that_is_not_known() {
        let programs = seen("Editor", &[INSTALLED]);
        let origin = programs.origin_of("Another", &folders(), |_| panic!("no file is read for an app not seen"));
        assert_eq!(origin, Origin::default());
    }

    #[test]
    fn the_origin_says_the_folder_the_signature_and_the_place_of_the_program() {
        let origin = origin_of(&seen("Editor", &[INSTALLED]), "Editor");
        assert_eq!(
            origin,
            Origin {
                location: r"C:\Program Files\Editor".to_string(),
                signature: Signature::Developer,
                is_in_unusual_place: false,
                launcher: None,
                has_name_twin: false,
                is_part_of_the_operating_system: false,
                icon: None,
            }
        );
        assert!(origin_of(&seen("editor", &[DOWNLOADED]), "editor").is_in_unusual_place);
    }

    #[test]
    fn of_several_programs_under_one_name_the_origin_describes_the_one_whose_path_sorts_first() {
        let programs = seen("Editor", &[DOWNLOADED, INSTALLED]);
        let mut path_asked_about = String::new();
        let origin = programs.origin_of("Editor", &folders(), |path| {
            path_asked_about = path.to_string();
            SignatureInTheFile::NotTold
        });
        assert_eq!(path_asked_about, INSTALLED);
        assert_eq!(origin.location, r"C:\Program Files\Editor");
        assert!(!origin.is_in_unusual_place);
    }

    #[test]
    fn a_file_with_no_signature_is_unsigned_unless_it_may_be_signed_outside_its_file() {
        let missing = |_: &str| SignatureInTheFile::Missing;
        assert_eq!(
            seen("editor", &[DOWNLOADED]).origin_of("editor", &folders(), missing).signature,
            Signature::Unsigned
        );
        assert_eq!(seen("Host", &[OF_WINDOWS]).origin_of("Host", &folders(), missing).signature, Signature::Unknown);
    }

    #[test]
    fn a_name_run_from_a_usual_place_and_an_unusual_one_has_a_twin() {
        assert!(origin_of(&seen("Editor", &[INSTALLED, DOWNLOADED]), "Editor").has_name_twin);
    }

    #[test]
    fn programs_that_are_all_in_usual_places_or_all_in_unusual_ones_are_not_said_to_be_twins() {
        assert!(!origin_of(&seen("Editor", &[INSTALLED, HELPER_OF_THE_INSTALLED]), "Editor").has_name_twin);
        assert!(!origin_of(&seen("editor", &[DOWNLOADED, r"D:\editor.exe"]), "editor").has_name_twin);
        assert!(!origin_of(&seen("Editor", &[INSTALLED]), "Editor").has_name_twin);
    }

    #[test]
    fn an_app_is_a_part_of_windows_only_when_every_program_under_its_name_is_inside_windows() {
        assert!(origin_of(&seen("Host", &[OF_WINDOWS]), "Host").is_part_of_the_operating_system);
        assert!(
            origin_of(&seen("Host", &[OF_WINDOWS, r"C:\Windows\explorer.exe"]), "Host").is_part_of_the_operating_system
        );
        assert!(!origin_of(&seen("Host", &[OF_WINDOWS, DOWNLOADED]), "Host").is_part_of_the_operating_system);
        assert!(!origin_of(&seen("Editor", &[INSTALLED]), "Editor").is_part_of_the_operating_system);
    }

    #[test]
    fn the_launcher_is_the_first_one_seen_for_the_app() {
        let mut programs = seen("Assistant", &[INSTALLED]);
        assert!(!programs.has_a_launcher_of("Assistant"));
        assert_eq!(origin_of(&programs, "Assistant").launcher, None);

        programs.remember_launcher("Assistant", "Editor");
        programs.remember_launcher("Assistant", "Terminal");
        assert!(programs.has_a_launcher_of("Assistant"));
        assert_eq!(origin_of(&programs, "Assistant").launcher, Some("Editor".to_string()));
    }

    #[test]
    fn forgetting_leaves_nothing_of_the_programs_that_ran_before() {
        let mut programs = seen("Editor", &[INSTALLED, DOWNLOADED]);
        programs.remember_launcher("Editor", "Terminal");
        programs.forget_every_program();

        assert!(!programs.has_a_launcher_of("Editor"));
        assert_eq!(origin_of(&programs, "Editor"), Origin::default());

        programs.remember_program("Editor", INSTALLED);
        let origin = origin_of(&programs, "Editor");
        assert!(!origin.has_name_twin, "the copy that ran before is not counted");
        assert_eq!(origin.launcher, None);
    }
}
