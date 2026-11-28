// SPDX-License-Identifier: AGPL-3.0-only

//! The dependency rules of the hexagonal layout, checked against what Cargo itself reports.
//!
//! Each layer is its own crate, and a crate can only use what its manifest lists, so the
//! compiler already stops a layer from reaching where it has no dependency. This test keeps
//! the manifests as designed: it fails when a dependency is added that crosses a layer, when
//! a crate appears that the rules do not know, or when the inner crates start reading from
//! the machine.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

/// The third-party crates each of ours may use. Anything else is a decision worth a review.
const THIRD_PARTY: &[&str] = &["serde", "serde_json"];

/// What each crate of ours may depend on among the others.
fn allowed_for(name: &str) -> Option<&'static [&'static str]> {
    Some(match name {
        // The rules: values in, values out.
        "sapiens-domain" => &[],
        // What the rules need from a machine, and what a host may ask of them.
        "sapiens-ports" => &["sapiens-domain"],
        // The session and the poller.
        "sapiens-application" => &["sapiens-domain", "sapiens-ports"],
        // A composition root is the only kind of crate that knows the application and an adapter.
        // This one is for hosts that are not written in Rust.
        "sapiens-core" => &["sapiens-application", "sapiens-ffi"],
        // And this one is the Windows host.
        "sapiens-windows" => &["sapiens-application", "adapter-windows"],
        // Adapters reach the rules through the ports only: never the application, never each
        // other. `sapiens-ffi` drives a session; each `adapter-*` crate serves one operating system.
        adapter if adapter == "sapiens-ffi" || adapter.starts_with("adapter-") => &["sapiens-domain", "sapiens-ports"],
        _ => return None,
    })
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..").canonicalize().unwrap()
}

/// Every crate in the workspace with the dependencies that end up in what it ships: normal
/// and build dependencies for any target, under whatever name they were given.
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
        let unreviewed: Vec<&&String> =
            theirs.iter().filter(|dependency| !THIRD_PARTY.contains(&dependency.as_str())).collect();
        assert!(unreviewed.is_empty(), "{name} uses third-party crates outside the reviewed list: {unreviewed:?}");
    }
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

/// Reading files, processes, the environment or the network is how code reaches the machine.
/// The domain, the ports and the application must not, whichever way the import is written.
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
