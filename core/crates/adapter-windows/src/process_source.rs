// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::BTreeMap;

use sapiens_domain::Provenance;
use sapiens_ports::driven::{Pid, ProcessSource};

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
