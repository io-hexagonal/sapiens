// SPDX-License-Identifier: AGPL-3.0-only
use std::path::Path;
use std::process::Command;

pub fn draft(mail_link: &str) -> bool {
    if cfg!(windows) {
        Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", mail_link])
            .status()
            .is_ok_and(|status| status.success())
    } else {
        false
    }
}

pub fn folder_showing(file: &Path) -> bool {
    if cfg!(windows) {
        Command::new("explorer").arg(format!("/select,{}", file.display())).spawn().is_ok()
    } else {
        false
    }
}
