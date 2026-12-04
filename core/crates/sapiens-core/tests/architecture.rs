// SPDX-License-Identifier: AGPL-3.0-only
#![allow(clippy::unwrap_used, clippy::expect_used, reason = "a test that cannot go on fails there and then")]
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

fn reviewed_third_party_crates_for(name: &str) -> &'static [&'static str] {
    match name {
        "sapiens-domain" => &["serde"],
        "sapiens-ffi" | "adapter-replay" => &["serde", "serde_json"],
        "adapter-windows" => &["windows"],
        "sapiens-windows" => &["aes-gcm", "hkdf", "miniz_oxide", "p256", "sha2"],
        _ => &[],
    }
}

fn allowed_for(name: &str) -> Option<&'static [&'static str]> {
    Some(match name {
        "sapiens-domain" => &[],
        "sapiens-ports" => &["sapiens-domain"],
        "sapiens-application" => &["sapiens-domain", "sapiens-ports"],
        "sapiens-core" => &["sapiens-application", "sapiens-ffi"],
        "sapiens-windows" => &["sapiens-domain", "sapiens-application", "sapiens-ffi", "adapter-windows"],
        adapter if adapter == "sapiens-ffi" || adapter.starts_with("adapter-") => &["sapiens-domain", "sapiens-ports"],
        _ => return None,
    })
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..").canonicalize().unwrap()
}

fn shipped_dependencies() -> BTreeMap<String, BTreeSet<String>> {
    let output = Command::new(env!("CARGO"))
        .args(["metadata", "--format-version", "1", "--no-deps", "--offline"])
        .current_dir(workspace_root())
        .output()
        .expect("cargo metadata runs");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let metadata: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    metadata["packages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|package| {
            let dependencies = package["dependencies"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|dependency| dependency["kind"] != "dev")
                .map(|dependency| dependency["name"].as_str().unwrap().to_string())
                .collect();
            (package["name"].as_str().unwrap().to_string(), dependencies)
        })
        .collect()
}

#[test]
fn every_crate_depends_only_on_the_layers_it_may() {
    let crates = shipped_dependencies();
    assert!(crates.len() >= 8, "the workspace was not read: {crates:?}");
    for (name, dependencies) in &crates {
        let allowed = allowed_for(name)
            .unwrap_or_else(|| panic!("{name} is not a crate the architecture knows: name a driven adapter adapter-*"));
        let (ours, theirs): (Vec<&String>, Vec<&String>) =
            dependencies.iter().partition(|dependency| crates.contains_key(*dependency));
        let crossing: Vec<&&String> =
            ours.iter().filter(|dependency| !allowed.contains(&dependency.as_str())).collect();
        assert!(crossing.is_empty(), "{name} may depend on {allowed:?} only, but also depends on {crossing:?}");
        let reviewed = reviewed_third_party_crates_for(name);
        let unreviewed: Vec<&&String> =
            theirs.iter().filter(|dependency| !reviewed.contains(&dependency.as_str())).collect();
        assert!(
            unreviewed.is_empty(),
            "{name} may use the third-party crates {reviewed:?} only, but also uses {unreviewed:?}"
        );
    }
}

#[test]
fn the_reviewed_third_party_crates_keep_the_operating_system_and_the_sealing_out_of_the_inner_crates() {
    for inner in ["sapiens-domain", "sapiens-ports", "sapiens-application", "sapiens-core"] {
        let reviewed = reviewed_third_party_crates_for(inner);
        assert!(reviewed.iter().all(|reviewed| *reviewed == "serde"), "{inner} is allowed {reviewed:?}");
    }
    assert_eq!(reviewed_third_party_crates_for("adapter-not-written-yet"), &[] as &[&str]);
}

#[test]
fn the_domain_uses_no_json_library_and_no_adapter_is_used_by_the_application() {
    let crates = shipped_dependencies();
    assert!(
        !crates["sapiens-domain"].contains("serde_json"),
        "the domain describes values; adapters choose the format"
    );
    let adapters: Vec<&String> = crates.keys().filter(|name| name.starts_with("adapter-")).collect();
    assert_ne!(adapters.len(), 0, "there is at least the replay adapter");
    for adapter in adapters {
        assert!(!crates["sapiens-application"].contains(adapter));
    }
}

#[test]
fn the_inner_crates_do_not_read_from_the_machine() {
    let forbidden = ["std::fs", "std::process", "std::env", "std::net", "std::{", "std::os", "std::io"];
    for inner in ["sapiens-domain", "sapiens-ports", "sapiens-application"] {
        let mut sources = Vec::new();
        collect_sources(&workspace_root().join("core/crates").join(inner).join("src"), &mut sources);
        assert!(!sources.is_empty(), "{inner} has no sources to check");
        for source in sources {
            let text = std::fs::read_to_string(&source).unwrap();
            for (number, line) in text.lines().enumerate() {
                let found = forbidden.iter().find(|pattern| line.contains(**pattern));
                assert!(found.is_none(), "{}:{}: {inner} may not use {}", source.display(), number + 1, found.unwrap());
            }
        }
    }
}

#[test]
fn the_windows_host_takes_the_two_documents_from_the_json_adapter_and_never_its_c_interface() {
    let mut sources = Vec::new();
    collect_sources(&workspace_root().join("apps/windows/src"), &mut sources);
    assert!(!sources.is_empty(), "the Windows host has no sources to check");
    for source in sources {
        let text = std::fs::read_to_string(&source).unwrap();
        for (number, line) in text.lines().enumerate() {
            let names_only_the_documents =
                line.matches("sapiens_ffi").count() == line.matches("sapiens_ffi::documents").count();
            assert!(
                names_only_the_documents,
                "{}:{}: a Rust host may use sapiens_ffi::documents and nothing else of the JSON adapter",
                source.display(),
                number + 1
            );
        }
    }
}

#[test]
fn the_c_interface_hands_out_only_the_session_that_outlives_its_rules() {
    let mut sources = Vec::new();
    collect_sources(&workspace_root().join("core/crates/sapiens-core/src"), &mut sources);
    let text: String = sources.iter().map(|source| std::fs::read_to_string(source).unwrap()).collect();
    assert!(!text.contains("JudgeSession"), "the C interface takes its session from session_for_a_host");
    assert_eq!(text.matches("into_raw(").count(), 1, "one place makes a session for the C interface");
    assert!(text.contains("into_raw(session_for_a_host())"), "and it makes it with session_for_a_host");
}

#[test]
fn panics_unwind_in_both_profiles_so_the_c_interface_can_turn_one_into_an_error_reply() {
    let manifest = std::fs::read_to_string(workspace_root().join("Cargo.toml")).unwrap();
    for profile in ["[profile.dev]", "[profile.release]"] {
        let settings = manifest.split(profile).nth(1).and_then(|after| after.split("\n[").next());
        let unwinds = settings.is_some_and(|settings| settings.lines().any(|line| line.trim() == "panic = \"unwind\""));
        assert!(unwinds, "{profile} must say panic = \"unwind\"");
    }
}

fn collect_sources(folder: &Path, sources: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect_sources(&path, sources);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            sources.push(path);
        }
    }
}
