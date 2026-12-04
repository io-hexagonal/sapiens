// SPDX-License-Identifier: AGPL-3.0-only
use std::path::Path;
use std::process::Command;

use crate::host::Desktop;

#[derive(Debug, Clone, Copy, Default)]
pub struct DesktopOfThisComputer;

impl Desktop for DesktopOfThisComputer {
    fn open_a_draft(&mut self, mail_link: &str) -> bool {
        if cfg!(windows) {
            Command::new("rundll32")
                .args(["url.dll,FileProtocolHandler", mail_link])
                .status()
                .is_ok_and(|status| status.success())
        } else {
            false
        }
    }

    fn show_in_its_folder(&mut self, file: &Path) {
        if cfg!(windows) {
            let _ = Command::new("explorer").arg(format!("/select,{}", file.display())).spawn();
        }
    }
}
