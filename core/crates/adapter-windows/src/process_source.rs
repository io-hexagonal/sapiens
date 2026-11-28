// SPDX-License-Identifier: AGPL-3.0-only

//! Running programs, grouped into apps, and where each app comes from.
//!
//! Where to start: a snapshot of the process list gives each process its identifier, its
//! parent and its image name; the full image path and the processor times come from a
//! handle to the process. From those:
//!
//! * `cpu_by_app` is the processor time each app gained since the previous call, as a
//!   percentage of one core;
//! * `app_of` is the naming rule. Decide here what "the same app" means on Windows (helper
//!   processes count as the app that owns them) and make every other adapter ask this one;
//! * `provenance` is who signed the program (its Authenticode signature), where it runs
//!   from, and which app started it. Leave anything that cannot be read at its default,
//!   which the rules read as "not known" and never hold against an app.

use std::collections::BTreeMap;

use sapiens_domain::Provenance;
use sapiens_ports::driven::{Pid, ProcessSource};

/// Reads the processes of a Windows machine. Not written yet: reports none, and knows no origins.
#[derive(Debug, Default)]
pub struct WindowsProcessSource;

impl WindowsProcessSource {
    pub fn new() -> Self {
        Self
    }
}

impl ProcessSource for WindowsProcessSource {
    fn reset(&mut self) {}

    fn cpu_by_app(&mut self) -> BTreeMap<String, f64> {
        BTreeMap::new()
    }

    fn app_of(&mut self, _pid: Pid) -> Option<String> {
        None
    }

    fn bundled_apps(&mut self) -> Vec<String> {
        Vec::new()
    }

    fn provenance(&mut self, _app: &str) -> Provenance {
        Provenance::default()
    }
}
