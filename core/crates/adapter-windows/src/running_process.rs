// SPDX-License-Identifier: AGPL-3.0-only
use crate::processor_share::ProcessorTime;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RunningProcess {
    pub pid: u32,
    pub pid_of_what_started_it: u32,
    pub path: String,
    pub processor_time: Option<ProcessorTime>,
}
