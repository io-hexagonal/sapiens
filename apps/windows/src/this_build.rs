// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_domain::{InvalidReportWriter, ReportWriter};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const BUILD_WHEN_NONE_WAS_STATED: &str = "unknown";

/// # Errors
/// Refuses a build identifier the report format does not allow.
pub fn written_by(build_stated_when_it_was_built: Option<&str>) -> Result<ReportWriter, InvalidReportWriter> {
    ReportWriter::stating(VERSION, build_stated_when_it_was_built.unwrap_or(BUILD_WHEN_NONE_WAS_STATED))
}
