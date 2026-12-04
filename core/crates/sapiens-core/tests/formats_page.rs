// SPDX-License-Identifier: AGPL-3.0-only
#![allow(clippy::unwrap_used, clippy::expect_used, reason = "a test that cannot go on fails there and then")]
use std::path::Path;

use serde_json::Value;

const INVITATION_AS_SPECIFIED: &str = include_str!("../../../fixtures/formats/invitation.json");
const REPORT_AS_SPECIFIED: &str = include_str!("../../../fixtures/formats/report.json");

fn json_examples_on_the_formats_page() -> Vec<Value> {
    let page = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../docs/formats.md");
    let text = std::fs::read_to_string(&page).unwrap_or_else(|error| panic!("cannot read {}: {error}", page.display()));
    let examples =
        text.split("```json\n").skip(1).map(|from_the_example| from_the_example.split("```").next().unwrap());
    examples.map(|example| serde_json::from_str(example).expect("an example on the formats page is JSON")).collect()
}

#[test]
fn the_examples_on_the_formats_page_are_the_fixtures_the_tests_read() {
    let fixtures: Vec<Value> =
        [INVITATION_AS_SPECIFIED, REPORT_AS_SPECIFIED].map(|fixture| serde_json::from_str(fixture).unwrap()).to_vec();
    assert_eq!(json_examples_on_the_formats_page(), fixtures);
}
