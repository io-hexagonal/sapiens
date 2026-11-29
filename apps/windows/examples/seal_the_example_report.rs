// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_domain::{base64url, Invitation};
use sapiens_windows::sealed_report::seal;

const REPORT: &str = include_str!("../../../core/fixtures/formats/report.json");
const INVITATION: &str = include_str!("../../../core/fixtures/formats/invitation.json");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let invitation: Invitation = serde_json::from_str(INVITATION)?;
    println!("{}", base64url::encode(&seal(REPORT.as_bytes(), &invitation)?));
    Ok(())
}
