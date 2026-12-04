// SPDX-License-Identifier: AGPL-3.0-only
use std::path::PathBuf;
use std::process::{Command, ExitCode};

#[path = "src/this_build.rs"]
mod this_build;

const VARIABLE_NAMING_THE_SITE: &str = "SAPIENS_SITE_ADDRESS";
const VARIABLE_NAMING_THE_BUILD: &str = "SAPIENS_BUILD";
const PROFILE_THAT_SHIPS: &str = "release";
const CHECK_OF_THE_SITE_ADDRESS: &str = "../../scripts/check-site-address.sh";
const CONFIGURATION_THE_CHECK_HOLDS_TO_IT: &str = "Release";

fn main() -> ExitCode {
    let check = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default()).join(CHECK_OF_THE_SITE_ADDRESS);
    println!("cargo::rerun-if-env-changed={VARIABLE_NAMING_THE_SITE}");
    println!("cargo::rerun-if-env-changed={VARIABLE_NAMING_THE_BUILD}");
    println!("cargo::rerun-if-changed={}", check.display());
    let build = std::env::var(VARIABLE_NAMING_THE_BUILD).ok();
    if let Err(refusal) = this_build::written_by(build.as_deref()) {
        println!(
            "cargo::error={VARIABLE_NAMING_THE_BUILD} is \"{}\", which a report cannot state: {refusal}. The host \
             would refuse every session, so the build is refused. Leave it unset to build a host whose reports say \
             the build is unknown.",
            build.unwrap_or_default()
        );
        return ExitCode::FAILURE;
    }
    let ships = std::env::var("PROFILE").is_ok_and(|profile| profile == PROFILE_THAT_SHIPS);
    let Ok(address) = std::env::var(VARIABLE_NAMING_THE_SITE) else {
        return ExitCode::SUCCESS;
    };
    if !ships {
        return ExitCode::SUCCESS;
    }
    match Command::new("sh").arg(&check).args([CONFIGURATION_THE_CHECK_HOLDS_TO_IT, &address]).output() {
        Ok(checked) if checked.status.success() => ExitCode::SUCCESS,
        Ok(_) => {
            println!(
                "cargo::error={VARIABLE_NAMING_THE_SITE} is \"{address}\", which {} refuses: it is not the https \
                 address of the published site. It goes into the mail that carries a report, so a release build is \
                 refused. Leave it unset to build a host whose mail gives no address.",
                check.display()
            );
            ExitCode::FAILURE
        }
        Err(reason) => {
            println!(
                "cargo::error={VARIABLE_NAMING_THE_SITE} is checked by {}, which needs sh, and sh could not be \
                 started: {reason}",
                check.display()
            );
            ExitCode::FAILURE
        }
    }
}
