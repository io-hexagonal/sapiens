// SPDX-License-Identifier: AGPL-3.0-only
#![allow(clippy::unwrap_used, clippy::expect_used, reason = "a test that cannot go on fails there and then")]
use std::collections::BTreeMap;

const EXPORTING_SOURCE: &str = include_str!("../src/lib.rs");
const C_HEADER: &str = include_str!("../include/sapiens_core.h");
const NAME_START: &str = "sapiens_";

fn parameter_count_by_function(declarations: &str) -> BTreeMap<String, usize> {
    let without_line_breaks = declarations.replace('\n', " ");
    let mut counts = BTreeMap::new();
    for (start, _) in without_line_breaks.match_indices(NAME_START) {
        let rest = &without_line_breaks[start..];
        let name_length = rest.find(|character: char| !character.is_ascii_alphanumeric() && character != '_').unwrap();
        let (name, after_the_name) = rest.split_at(name_length);
        let Some(parameters) = after_the_name.strip_prefix('(').and_then(|list| list.split(')').next()) else {
            continue;
        };
        let parameters = parameters.trim().trim_end_matches(',');
        let count = if parameters.is_empty() || parameters == "void" { 0 } else { parameters.split(',').count() };
        counts.insert(name.to_string(), count);
    }
    counts
}

fn exported_by_the_library() -> BTreeMap<String, usize> {
    let exports: Vec<&str> = EXPORTING_SOURCE.split("#[no_mangle]").skip(1).collect();
    let signatures: Vec<&str> = exports.iter().map(|export| export.split('{').next().unwrap()).collect();
    let declared = parameter_count_by_function(&signatures.join(";"));
    assert_eq!(declared.len(), exports.len(), "every exported function is named sapiens_…");
    declared
}

#[test]
fn the_c_header_declares_exactly_the_functions_the_library_exports_with_as_many_parameters() {
    let exported = exported_by_the_library();
    assert!(exported.len() >= 10, "the exports were not read: {exported:?}");
    assert_eq!(parameter_count_by_function(C_HEADER), exported);
}
