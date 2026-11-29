// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::BTreeMap;

use sapiens_domain::Origin;
use sapiens_ports::driven::{Pid, ProcessSource};

use crate::machine::processes::{self, Processes};

#[derive(Debug)]
pub struct WindowsProcessSource {
    processes: Processes,
}

impl WindowsProcessSource {
    pub fn new() -> Self {
        WindowsProcessSource { processes: Processes::new() }
    }
}

impl Default for WindowsProcessSource {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcessSource for WindowsProcessSource {
    fn reset(&mut self) {
        self.processes.reset();
    }

    fn cpu_by_app(&mut self) -> BTreeMap<String, f64> {
        self.processes.cpu_by_app()
    }

    fn app_of(&mut self, pid: Pid) -> Option<String> {
        u32::try_from(pid).ok().and_then(processes::app_of)
    }

    fn origin_of(&mut self, app: &str) -> Origin {
        self.processes.origin_of(app)
    }
}
