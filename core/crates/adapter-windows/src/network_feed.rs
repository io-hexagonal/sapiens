// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::BTreeMap;

use sapiens_domain::ConnectionBurst;
use sapiens_ports::driven::NetworkFeed;

#[derive(Debug, Default)]
pub struct WindowsNetworkFeed;

impl WindowsNetworkFeed {
    pub fn new() -> Self {
        Self
    }
}

impl NetworkFeed for WindowsNetworkFeed {
    fn is_network_visible(&mut self) -> bool {
        false
    }

    fn drain(&mut self) -> BTreeMap<String, ConnectionBurst> {
        BTreeMap::new()
    }
}
