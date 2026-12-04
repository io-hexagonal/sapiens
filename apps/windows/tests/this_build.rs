// SPDX-License-Identifier: AGPL-3.0-only
#![allow(clippy::unwrap_used, clippy::expect_used, reason = "a test that cannot go on fails there and then")]
use sapiens_windows::this_build;

const BUILD_SCRIPT: &str = include_str!("../build.rs");

#[test]
fn a_build_a_report_cannot_state_is_refused_when_the_host_is_compiled_by_the_rule_that_refuses_it_at_run_time() {
    for refused in ["", "6 (beta)", "1.0 RC"] {
        assert!(this_build::written_by(Some(refused)).is_err(), "{refused:?}");
    }
    assert!(this_build::written_by(Some("2026.12.04-7")).is_ok());
    assert!(this_build::written_by(None).is_ok(), "the version of the package can be stated");
    assert!(BUILD_SCRIPT.contains("#[path = \"src/this_build.rs\"]"), "the build script compiles the same rule");
    assert!(BUILD_SCRIPT.contains("this_build::written_by(build.as_deref())"), "and refuses what it refuses");
}
